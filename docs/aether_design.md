# The Æther, a dream: the design

This file is binding for the writers. `world.md`, `maps.md` and `place.md` beside it hold reasons, trials and
drawings; where they differ from this file, this file wins. Paths are relative to `tree/crates/`, `game/`, `gen/` and
so on mean `game/src/`, `gen/src/`. Every figure, name and text that is not the owner's word is our own and marked
APPROX in the code. In code the word is `Aether`, for the player "Æther". "Land" is the Overworld or the Nether.
Nothing here was compiled. A time marked "worked out" follows from the figures of R584 and R585 and was not measured.

Contents: 1 the choice, 2 the story, 3 the place, 4 sky, clouds and light, 5 sounds and words, 6 the dimension, 7 the
spawn points, 8 sleep and waking, 9 saves, old worlds, death, commands, 10 the maps, 11 the screen, 12 contracts, 13
the units, 14 cost and risks, 15 what the owner decides, 16 what the critics said and was done otherwise.

## 1. The choice

1. **A fourth dimension**, `DimensionId::Aether`, code 3, folder `the_aether`, with one new flag
   `DimensionType::dream` on which all its rules and its sky hang. A hidden region of the End would cost about as many
   lines (some 200), the compiler would name none of its places, and each forgotten one would let the End show
   through.
2. **One small island over a closed sea of the clouds of R587**, the house of R604 on it, under an evening that stands
   still. The clouds are drawn, not built. The lawn lies at layer 212 because the clouds reach from 192 to 212.
3. **The clock stands still in the dream.** Who wakes while it is night in the land wakes in the morning.
4. **The spawn points stand in the player's file** beside the one that is there, at most 64. A death works as today.
5. **The maps are drawn from the saved chunks on disk**, on one thread, anew in each dream. No picture is kept, so no
   map is ever out of date, and an old world has its maps at once.
6. **The screen of the bath** shows each point as a small island in the sky, with its own land on it.
7. **Three ways out**, so that nobody is stuck: the bath, the bed of the house (from the second dream on), a fall
   (from the second dream on).
8. **The first dream is slow, every later one is short** (8.6): who only wants to sleep turns over in the bed of the
   house and is in the morning some 13 seconds after he lay down (worked out).

**What is given up.** The land is not loaded while he dreams: furnaces, crops and creatures stand still, as they do
while he is in the Nether. Every night now costs two changes of dimension (section 14). An older build does not open a
world with a bed any more once this one has saved it (9.1).

**Settled between the three parts.**

| question | world.md | place.md | maps.md | here |
|---|---|---|---|---|
| ground, end of a fall | 220, 208 | 212, 193 | | 212 and 193: the pier lies at 204 |
| sky | Overworld painter, 23,800 | own values, 12,800 | morning | own values, 12,800, also behind the maps |
| flag | `dream` | `dream_sky` | | `dream` alone |
| plan | `DreamPlan` | `AetherPlan` | | `AetherPlan` |
| key of a point | dimension and cell | | a number | `WakeAt`: dimension and cell |
| anchor without a charge | can be picked | "dark" | cannot | can be picked, its light is weak |
| bed in the dream | wakes him | "asleep already" | | the line in the first dream, then it wakes him |
| screen opens | tick 20 in the bath | | in full white | in full white: tick 60 in the first dream, 30 later |
| count of dreams | `known`, `shape` | `dreams` | | `dreams`, and the house at the harbour (9.4) |
| biome of a point | saved | | from the map | from the map |

Left out on purpose: the door that opens at the tenth dream, a new sound for the flowers, the version number of the
island (a later build can read a missing one as the first).

## 2. The story

1. **The first time.** He sails. His eyes grow heavy as today, the picture goes black. He hears a fire, then his eyes
   open in a bed. Over his feet he sees three stands against a wide window, behind it a lawn, clouds, a glow in the
   west, and a ship that passes far out. The chat says: "You slept the whole way. This is not the harbour."
2. **He examines the house.** On the first stand lies the end poem, on the second the book "The Æther", which tells
   where he is, what the bath does and where one can wake. The third stand is bare; the book says that its book lies
   in the ship that brought him, whose cabin now stands open. There is food and a chest of gear. Through a wide pane
   beside the bed he sees the water of the bath, lit from below.
3. **He steps out.** Flowers beside a path, two lamps at the edge, a stair down to a pier in the clouds at which no
   ship lies, and lamps that go on over the clouds. He rings the bell on the pier, far out a horn answers, and a ship
   comes out of the haze.
4. **He steps into the bath.** It splashes, it grows bright, all is white. The white thins, and there is a sky in
   which his lands hang as small islands. He picks one, the white comes back, and he wakes: in that bed, at that
   anchor, or where his world began. If it was night there, it is morning.
5. **From then on** each sleep in a bed goes black after five seconds and leads into the same house. One more flower
   stands by the path each time. Who only wants to sleep it off turns over and sleeps on.

**Every sentence of the owner's message.**

| his words | the answer |
|---|---|
| "a new place entirely ... a sort of dreamworld" | the fourth dimension, sections 3 to 6 |
| "with a desire to promptly get back to the end" | ship, pier, lamps, bell and horn, the bare stand and the last page |
| "you examine the new house in which you woke up" | the house of R604 with larger windows, 3.3 |
| "the end poem" | "Harbour Light", word for word, on the first stand |
| "explanation about the spawning thing" | the book "The Æther", 5.2, on its first pages |
| "wake up in your bed by going in the baths" | 8.4, the bath and the pool; the bed in which he fell asleep is first |
| "The house is in Æther dimension" | yes; none is built near the spawn |
| "Not the full thing, but ... a cloudy dream" | one island, seven islets, no task, no creature |
| "choose where to wake up" | the screen, section 11 |
| "each of your spawn points with a map of the area" | sections 7 and 10 |
| "you pick one to spawn at" | he wakes there, and it is his respawn point from then on |
| "whenever you sleep in a bed you dream your way back" | 8.2, by the conditions that sleep has today; 9.4 |
| "cannot take damage", "don't need to eat" | 6.2; his breath does not run out either |

## 3. The place

x is east, z is south. Cell (px, py, pz) of the house plan lies at (px - 8, 212 + py, pz - 7), as `HousePlan::MIDDLE`
has it. Who stands on the lawn has his feet at 213. The same place in every world; it needs no seed.

### 3.1 From above

One character is one block. `"` grass, `:` path, `f` a place for a flower of the dreams, `*` cherry leaves, `~` water,
`v` stairs, `=` floor of porch, landing and pier, `i` End Rod on a post, `o` wool, `O` wool one block higher, `%` End
Stone, `c` chorus (on the yellow islet), `h` bench, `L` lantern on a fence, `M` hearth, `###` in the north the frame of
the door. The signs of the house are those of 3.3. The pier goes on to z 73 with rods at 47, 53, 59, 65 and 71 and the
bell at (0, 204, 72).

```text
  z   the marks stand at x -10, 0, 10 and 20
              |         |         |         |
 -54                                %%%%%
 -53                               %%%%%i%
 -52                              %%c%%%%%%
 -51                              %%%%c%%%%
 -50                              %%%%%%c%%
 -49                              %%%%%%%%%
 -48                              %%%hh%%%%
 -47                               %%%%%%%
 -46                              oo%%%%%
 -45                            oooooo
 -44                           Oooooo
 -43                           Ooooo
 -42                          oooooo
 -41                          ooooo
 -40                          ooo
 -39                         Ooo
 -38                        Ooooo
 -37                        Ooooo
 -36                        ooooo   """""
 -35                         oooo  """""""
 -34                         ooooo"""###"*"
 -33                          ooo"""""""***"
 -32                           o """"""*****
 -31                             """""""***"
 -30                             """"""""*""
 -29                             ""L"""""h""
 -28                              """"""h""
 -27                               """""""
 -26                                """""
 -25                             Oooooo
 -24                            Ooooooo
 -23                            ooooo
 -22                            ooooo
 -21                            oooo
 -20                            ooo
 -19                            ooo
 -18                  """"""""""":
 -17                """"""""""""""::
 -16              """"""""""""""""::"
 -15             """""""""""""""""::"
 -14            """""""""""""""""""::"
 -13           *"""""""""""""""""""::"
 -12          ***""""""""""""""""""::""
 -11         *****""""""""""""""""""::"
 -10         "***"""""""""""""""""""::""
  -9         ""*""""""""""""""""""""::""""
  -8        """"""""""""""""""""""""::"""""
  -7       """""###WWWWWWWW##WWWWW#"::""""""
  -6       """""#BB..p....BB#....p#"::"""""""
  -5       """""#...........#.www.#"::"""""""
  -4       """"M#...~~~~~...#.www.#"::""""""""
  -3       """"Mf...~~~~~...D.www.#"::""""""""
  -2       """"M#.h.~~~~~...#.www.#"::"""""""""
  -1     """""""#.h.~~~~~...#.....#"::"""""""""
   0     "~~~~~"V..h.h......##VVV##"::""""""""""
   1     ~~~~~~"V..TCT.......g...p#"::""""""""""
   2     ~~~~~~"V..h.h...........n#"::"""""""""""
   3     ~~~~~~"V...............uUW"::"""""""""""
   4     "~~~~~"V.................#"::"""""""""""
   5     """""""#kKk.c...le.e.e...#"::"""""""""""
   6       """""####WW##d##VVVVVVV#"::""""""""""
   7       """""""""""====="""""""""::""""""""""
   8       """""""""""====="""""""""::"""""""""
   9       """""""""""L===L"""""""""::""""""""
  10       """""""""""":::::::::::::::"""""""
  11       """""""f"f""::::::::::*::::""""""
  12       """"""""""f":::"f"f"*****"""""""
  13       """"""""f"f":::""f"f*****""""""
  14        """"""f"f"":::"f"f*******"""""
  15        """""""f"f":::""ff"*****"""""
  16        """"""f"""":::"f""f*****""""
  17         """""""ff":::""ff"""*"""""
  18           """f"f"":::"f""f""""""
  19              "f"f":::""ff""""
  20                 "i:::i"""
  21                   vvv
  22                   vvv
  23                   vvv
  24                   vvv
  25                   vvv
  26                   ===
  27                  i===i
  28                   ===
  29                   vvv
  30                   vvv
  31                   vvv
  32                   vvv
  33                 =======
  34                 =======
  35                 i=====i
  36                 =======
  37                 =======
  38                 =======
  39                 =======
  40                 =======
  41                 i=====i
```

### 3.2 Measures

- **Lawn**, first and last x of each row (in the drawing leaves hang over the edge at z -13 to -11):

```text
z -18 on: (-2, 9) (-4, 11) (-6, 12) (-7, 12) (-8, 13) (-8, 13) (-9, 14) (-10, 14)
z -10 on: (-11, 15) (-11, 17) (-12, 18) (-13, 19) (-13, 20) (-13, 20) (-13, 21) (-13, 21)
z  -2 on: (-13, 22) (-15, 22) (-15, 23) (-15, 23) (-15, 24) (-15, 24) (-15, 24) (-15, 24)
z   6 on: (-13, 23) (-13, 23) (-13, 22) (-13, 21) (-13, 20) (-13, 19) (-13, 18) (-13, 17)
z  14 on: (-12, 17) (-12, 16) (-12, 15) (-11, 14) (-9, 12) (-6, 9) (-3, 5)
```

- **Under it** a column has `3 + floor(17 * sqrt(max(0, 1 - ((x - 4) / 21)^2 - ((z - 1) / 20.5)^2)))` layers: grass,
  two of dirt, then calcite. The lowest cell lies at 193, so the underside is always in the clouds.
- **Path** (`DirtPath`, layer 212): x -1 to 1, z 10 to 20; x 2 to 13, z 10 and 11; x 12 and 13, z -8 to 9; from there
  two wide in the bend of the drawing to (9, 212, -18).
- **Pool**: water in layer 212, x -14 to -10, z 0 to 4, on calcite. It is a bath too (8.4). At x -15, z 1 to 3 it runs
  over: `Level` 1 at 212, `Level` 8 from 211 down to 192. It stands still because its box is warded
  (`world/fluid_flow.rs:589`), so the wards must be set before any land is asked for.
- **Way down**, three wide (x -1 to 1), with three free rows at its head, on its landing and at its foot: stairs at z
  21 to 25 in the layers 212 to 208, a landing z 26 to 28 in layer 207, stairs at z 29 to 32 in the layers 207 to 204,
  all facing north, two or three blocks of calcite under each. Two End Rods on posts at (-2, z 20) and (2, z 20), two
  at the landing (-2 and 2, z 27).
- **Pier**: `pier_cells(Direction::East, BlockPos::new(0, 204, 33), c)` (`gen/great_ship.rs:126`): z 33 to 73.
- **Lumps of wool**, small clouds of different sizes: all cells with `dx^2 + dz^2 <= r^2` round a middle, and under them
  the same with `r - 1`. A half height is a `WoolSlab` on `Wool`. What was there before stays, and the earlier lump
  wins. Three of them have a second puff, one block of wool on top of a cell, beside the way and never on it.

| middle (x, z) | r | height of the feet | puff on the cells |
|---|---|---|---|
| (9, -20) | 1.5 | 212.5 | |
| (10, -23) | 2.5 | 212 | (8, -24), (9, -25) |
| (13, -25) | 1.5 | 211.5 | |
| (7, -34) | 2 | 210.5 | |
| (6, -37) | 2.5 | 210 | (4, -38), (4, -37), (5, -39) |
| (7, -41) | 1.5 | 209.5 | |
| (9, -43) | 2.5 | 209.5 | (7, -43), (7, -44) |
| (12, -46) | 2 | 209 | |

  A walk over the grid finds the way from the lawn to the yellow bench and back without a jump (46 steps, no step over
  half a block), and no single cell cuts it.
- **Islets**: a disc of radius r, `1 + floor(1.3 * sqrt(r * r - d * d))` layers at the distance d from its middle.

| islet | middle | r | top layer | what stands there |
|---|---|---|---|---|
| of the door | (14, -31) | 5.4 | 210 | door at (14, 211, -34) in a frame, a cherry tree, two benches, a lantern |
| the yellow one | (14, -50) | 4.6 | 208 | End Stone, a chorus trunk of 3 with its flower, two more, a lamp, a bench |
| in the west window | (-92, 0) | 5 | 211 | a cherry tree at (-93, 212, -1), a lantern at (-90, 213, 2) |
| south-west | (-58, 44) | 7 | 208 | two cherry trees |
| north-east | (62, -34) | 6 | 215 | bare calcite, a lantern |
| south-east | (48, 54) | 4 | 206 | grass, nothing else |
| north-west | (-34, -62) | 5 | 213 | a chair that looks into the glow, a lantern beside it |

- **Lamps of the road** at (-16, 90), (15, 108), (-14, 176), (13, 196), (-12, 218): the cells of `RoadStone` with its
  lamp at layer 208 and a `SeaLantern` at 207. The gap between them is for the ship. The first two are seen from the
  pier.
- **Trees**: 4 or 5 `Log(Cherry)`, leaves from the second highest block on in discs of radius 2, 2, 1 (beside the path
  3, 3, 2, 1), all with `Persistent` 1. `PinkPetals` under the two on the lawn. A `ShortGrass` on every ninth and a
  small flower on every fortieth cell of the lawn by a hash with a fixed seed, never beside the path or in a place
  `f`.
- **Places `f`** (x, z), layer 213, in their order, the nearest to the door first:

```text
(-4, 11) (-3, 12) (3, 12) (-3, 13) (4, 13) (5, 12) (-6, 11) (3, 14) (-5, 13) (-4, 14) (-3, 15)
(5, 14) (6, 13) (4, 15) (-6, 14) (3, 16) (-5, 15) (5, 15) (-3, 17) (-4, 17) (4, 17) (-6, 16)
(6, 16) (5, 17) (3, 18) (-4, 18) (-3, 19) (-6, 18) (6, 18) (4, 19) (-5, 19) (5, 19)
```

  The kinds go round: AzureBluet, Cornflower, OxeyeDaisy, PinkTulip, Allium, WhiteTulip, LilyOfTheValley, BlueOrchid;
  the tenth is a Torchflower.
- **Biome** of all chunks: `CherryGrove`, for the green of the grass and the names on the debug screen.

| sign | block |
|---|---|
| lawn, rock, path | `GrassBlock`, `Dirt`, `Rock(Calcite)`, `DirtPath` |
| clouds that carry | `Wool(White)`, `WoolSlab(White)` |
| stairs, landing, pier | `RockStairs(EndStoneBricks)`, `Rock(EndStoneBricks)` |
| posts with their rods | `Rock(PurpurBlock)`, `EndRod` upright |
| the door without a house | `WoodDoor(DarkOak)` in `StrippedLog(DarkOak)`, shut |
| benches and chair | `WoodStairs(Cherry)`; on the yellow islet `RockStairs(PurpurBlock)` |
| yellow islet | `Rock(EndStone)`, `ChorusPlant`, `ChorusFlower`, `Rock(PurpurBlock)` with `EndRod` |
| lanterns outside, bell | `Fence(Spruce)` with `Lantern`; `Bell` |

No new block and no new item. The chorus plant is warded and written without neighbour updates, or it would fall.

### 3.3 The house

The house of R604 with a second drawing. The harbour keeps its own, so nothing moves in the owner's world.

```text
      0123456789012345678
z  0  ###WWWWWWWW##WWWWW#    V  a tall window: Glass in the layers 1 to 3, wall at 4, floor at 0,
z  1  #BB..p....BB#....p#       and the wall of the gable over it. All other signs as in HOUSE.
z  2  #...........#.www.#
z  3  #...~~~~~...#.www.#    1. the south wall is a window from 11 to 17,
z  4  f...~~~~~...D.www.#       the west wall from 7 to 11
z  5  #.h.~~~~~...#.www.#    2. the wall between bed and bath is a window from 14 to 16
z  6  #.h.~~~~~...#.....#    3. two sea lanterns under the water of the bath, at (15, -1, 3) and (15, -1, 4)
z  7  V..h.h......##VVV##    4. the table stands one row further north
z  8  V..TCT.......g...p#    5. the nightstand is at (17, 9), on the other side of the bed
z  9  V..h.h...........n#    6. the post with the lantern is at (9, 12), beside the door
z 10  V...............uUW    7. the second stand holds "The Æther"
z 11  V.................#
z 12  #kKk.c...le.e.e...#
z 13  ####WW##d##VVVVVVV#
```

From the bedside the whole water is seen through the pane, from the pillow one lit pane (108 and 0 of 108 points of the
water by the `sees` of the test in `house_plan.rs:454`, rebuilt in Python).

| place | cell | place | cell |
|---|---|---|---|
| head of the bed | (9, 213, 3) | bedside | (8, 213, 2) |
| poem | (6, 213, 5) | the book of the Æther | (4, 213, 5) |
| bare stand | (2, 213, 5) | gear | (5, 213, 1) |
| food | (-3, 213, 5) | fire | (-8, 213, -3) |
| water of the bath | (6, 212, -5) to (8, 212, -2) | doorstep | (0, 213, 8) |

In code: `HousePlan` holds its drawing and the stock of its second stand. `HousePlan::new(c)` keeps `HOUSE`,
`HousePlan::dreamt(c)` takes `DREAM_HOUSE`. `sign` (`gen/house_plan.rs:77`), `back_of_chair` and `stock` become
methods. `V` joins the signs of the gable (`:193`). The lanterns under the water are an arm of `state` for the dreamt
house alone. All cells with a name (`house_plan.rs:121` to `:147`) stay where they are.

### 3.4 What is guarded, and what is free

| warded box | from | to |
|---|---|---|
| house and porch | (-9, 211, -8) | (11, 221, 10) |
| pool and its fall | (-16, 190, -1) | (-9, 213, 5) |
| way down | (-2, 202, 20) | (2, 215, 32) |
| pier | (-3, 202, 33) | (3, 206, 73) |
| walk in the north, both islets | (4, 203, -55) | (20, 219, -19) |

He may dig, plant and build on the lawn and on the five far islets.

**What falls into the clouds comes back.** Once a tick, for all of `EntityStore::things` (`mobs/entity_store.rs:624`)
with their feet under layer 193: an **item** goes to the doorstep; a **boat**, with a chest or without, goes to
(3, 213, 9) beside the porch, its chest and its contents with it and nobody in it; a **falling block** goes to the
doorstep as its item. Arrows, orbs, pearls, clouds of potions and creatures may go. They are moved by
`EntityStore::cross` (`:643`), which marks both chunks, and lie at rest. The look at the rider comes first: one who
rides a boat over the edge falls or wakes by 8.4, and his boat is set beside the porch. `sweep_void` (`:1832`) would
remove every one of them for good at 64 blocks under the lowest layer. Items never vanish with age there.

### 3.5 What there is to find

The bell that is answered; a door without a house that opens on nothing, with the yellow islet in the middle of its
frame; the yellow islet, a crumb of the End with a bench before a fruit that he cannot have here; the flowers, one for
each dream up to 32, set only where the ground is grass and the cell is empty; for one with wings, a chair on the
islet in the north-west. None of it is a task.

### 3.6 The ship far out (second writer of unit 2)

A `ShipSight` as the End has them (`core/ship_sight.rs:19`), awake, all lamps lit, white sails. No pier, no wards, no
place in the fleet: nobody can board her.

- **Her blocks** lie in the docks of the Aether: `GreatShip::dreamt()`: id (0, 0), heading West, White, mooring
  **(123, 104, 206)**. place.md has 204 there, but then her keel lies at 183 and her 75 layers end at 257, over the
  last layer 255 of the world, and the decoration panics. She is seen 100 higher by her drift instead.
- `Generator::decorate`, arm Aether, for a chunk with x from `DOCKS_FROM_CHUNK` on: `cells_in`, then
  `change_state(change, true, c)` for each change, no stocks.
- **Way.** A number `s`, one more each tick that no loading screen covers, 1,900 when the dream opens.
  `now = Drift::MOORED.now + (320 - 0.2 * s, 100, 0)`, `prev` that of the tick before. Four blocks a second from the
  moon to the glow, her bow at x `320 - 0.2 * s`, 160 long, her hull at z 130 to 162.

| s | what she does |
|---|---|
| 450 to 3,699 | she is in the list of the sights; at both ends the haze (192 blocks) hides her from pier and islets |
| 700 to 3,300 | she is seen from the pier |
| 1,600 | the horn, 12 blocks from the ear on her side |
| 3,700 to 5,449 | she is not in the list: a pause of 1,750 ticks. At 5,450 s becomes 450 |

- **The bell calls her.** A ring while s is 3,350 to 5,449 sets it to 500. The horn answers after 50 ticks as always,
  and 150 ticks later, at 700, she comes out of the haze in the east, while he stands on the pier.
- `ship_sights` (`game/session/ship_view.rs:53`) gives her in the Aether; `kept_rects` (`voyage.rs:247`) returns early
  outside of the End, so her chunks `grown(DOCK_RING)`, 16 by 9, are added before that return, for s under 3,700 or from
  5,250 on. With one ring less the chunks beside her hull would not become `Full` and so not be lit. While she is in the
  list the loading screen waits for her sections (`renderer.rs:1799` on), so the chunks must be kept from the first tick
  on.
- **One switch**, `const SAILS: bool` in `game/session/far_ship.rs`. With `false` there is no sight, no kept chunk and
  no answer but the horn, and all else stands as it is.

## 4. Sky, clouds and light

One file `render/dream_look.rs` holds all constants. The branch in `draw_world` is `scene.world.dimension.dream`,
beside the one of the End (`render/renderer.rs:663` to `:697`, `:858`).

| constant | value |
|---|---|
| `DREAM_TICK`, a `Clock` of its own for the bodies | 12,800: sun 8.7 degrees under the west, full moon in the east |
| `DREAM_ZENITH`, `DREAM_HORIZON` | 5C66AC, E4D6E4 |
| `DREAM_GLOW`, on the side of the sun; `DREAM_STARS` | FFCB96 at 0.55; 0.35 |
| `DREAM_AMBIENT`, `DREAM_SKY_FACTOR`, `DREAM_SKY_RGB` | (0.16, 0.15, 0.19), 0.55, F4E8F2 |

- **Sky**: `SkyInput` gets `dream: bool`. `SkyTones::dream()` holds these values for both ways of drawing.
  `GpuSkyUniform::of` takes it, and `SkyRenderer::draw_dream` stands beside `draw` as `draw_end` does. Rain and thunder
  are 0 in a dimension without weather (the level of the Overworld travels along, `travel.rs:339`). The shader of the
  sky does not change. Fog: no ramp but that of the render distance, and it takes the colour of the sky behind each
  place, the glow included (`Fog::into_sky`; `fog_toward` in `terrain.wgsl`, `flat.wgsl` and `skin.wgsl`). With one
  colour the sails of the ship would come as a pale shape, chunk by chunk.
- **Light**: `LightMap::build_in(DREAM_SKY_FACTOR, DREAM_SKY_RGB, gamma, ambient)`, with Night Vision as elsewhere.
- `in_open_air` (`renderer.rs:2202`) answers no in the dream, as in the End: the islands float.

**Clouds**: the layer of R587 drawn twice, base 192 as it is (`cloud_sky.rs:23`). `clouds.wgsl` has one thing new:
behind land that the haze has taken the clouds show as far as it has (`melted`), or the ship would be a hole in them.

| | the sea | the heaps above |
|---|---|---|
| underside | 192 | 256 |
| shore, over which there is cloud | -0.72 (under `STRENGTH_FLOOR`, so every cell has 3 blocks at least) | 0 |
| sheet of haze | 0.50 | 0 |
| light, glow | F6F0FA, FFCB96 at 0.40 | the same |
| shift of the map | none | 2,048 east, 1,024 south |

- The second half of `CloudSky::of`, from the colours on, moves into a function that takes shore, sheet, light, glow and
  the direction of the sun; `CloudSky::dream(ticks: f64, upper: bool) -> CloudSky` calls it. The wind goes by the game
  time, which runs.
- `CloudRays::raised(self, by: f64, shift: (f64, f64)) -> CloudRays` takes `by` from `height` and `shift` from `at`.
- `WorldFrame` gets `high_clouds: Option<CloudRays>`; `GpuWorld` a second `GpuClouds` with the same copy of the depth
  (`gpu_world.rs:457` to `:466`). The layer further from the eye is drawn first (`CloudRays::is_overhead`): the heaps
  for one under them, the sea for one who flies over them. The processor's way calls `draw` twice.
- In the dream the sea is Fancy always; Fast leaves out the upper layer.
- Cost, by a port to Python: 5 to 7 steps a pixel for the sea, about what flying over clouds costs today, 3 more for
  the upper layer. **Measured first** (13, unit 2): if a frame at the pier takes longer than 16.6 ms, the upper layer
  goes.

**Behind the maps** (11): `Renderer::draw_dream_sky(&mut self, seconds: f32)`, the body of `draw_panorama`
(`renderer.rs:1216`) with these values, the sea alone, eye at y 226, pitch 9 degrees down, 70 degrees wide, half a
degree a second. It has no white: `ScreenEffects` tint only the world, and the overlay with the islands and the words
is laid over it untinted (`shaders/present.wgsl:81` to `:93`). The white is a part of the screen (11.3).

**Letters**: `bitmap_font.rs` gets Æ and æ beside its table of 95; a font of a pack has none and falls back to it.

```text
 .####   .....
 #.#..   .....
 #.#..   ##.#.
 #####   ..#.#
 #.#..   .####
 #.#..   #.#..
 #.###   .####
```

## 5. Sounds and words

### 5.1 Sounds

All of them exist; the crate `haiku_audio` is not touched.

| moment | sound |
|---|---|
| waking, and every 80 ticks in the house | `FireCrackle`, as `tend_fire` does it (`game/session/harbour.rs:207`) |
| 60 ticks after his eyes open | `Horn`, 12 blocks from the ear, from the south |
| the bell, then 50 ticks later | `Bell`, then `Horn` from the south; not again within 300 ticks |
| outdoors | `set_wind`: 0 in the box of the house, 0.08 on the lawn, 0.16 under layer 212, up to 0.6 in a fall |
| bath and pool: first tick, the tick of its light; a place is picked | `BathSplash`, `BathLight`; `LightReturns` |
| an island of the screen is chosen | `Chime` |

### 5.2 The books

The poem stays word for word. New: `BookId::TheAether` = 3, `render/books/the_aether.txt`. A page has at most 12 lines
of 22 characters (`BookText::PAGE_LINES`, `LINE_CHARS`), a title 15; all lengths were counted. The way out stands on
the first three pages after the cover page, the moods behind it.

```book
The Æther
---
You are asleep.
Do not worry about it.
The ship has come in,
and you lie well.

This is the Æther. It
is what the clouds are
when nobody looks up.
---
When you want to wake,
go through the door
across from the fire
and step into the
bath. Stand still
until it is bright.

In the water you see
every place where you
can wake up. The pool
outside does the same.
---
They are the beds you
have slept in, the
anchors you have lit,
and the place where
your world began. Each
shows you the land
around it.
---
Pick one. You wake up
there, and it is your
home until you pick
another.

If you lay down at
night, it is morning.
---
Nothing here can hurt
you. Nothing bites.
Nobody is hungry. You
may walk, read, sit
down, and be late for
everything.
---
If you fall, you fall
through white, and
wake up where you last
lay down. It is the
same with all dreams.
Only the first one
does not let you go
like that.
---
From now on every bed
leads here. Lie down
in your own house or
in a hole in a hill,
and you will hear this
fire.
---
Once you know the way,
and only want to sleep
it off, turn over in
this bed, or lie down
in it again. You wake
where you lay down.
---
What you carry comes
along, both ways. What
you leave lies here
when you come back.
What falls into the
clouds is found on the
doorstep.
---
It is the house at the
quay, if you know that
one. Only the windows
are larger. That is
how one remembers a
house.
---
A path goes down to a
pier. There is a bell
on it. Ring it if you
like. She is far out,
but she answers.
---
The third stand is
bare. The master never
brought his book. He
read in bed. His door
is open now, aft on
the open deck of the
ship that brought you.
Go and get it.
```

`warm_water.txt`, for the house in the End, new text in the same file:

```book
The Warm Water
---
This is the house of
the harbour master. He
is not in. He has not
been in for long.
---
Eat what is in the one
chest and take what is
in the other. Nobody
will come for it.
---
Few come here with
their eyes open. Who
comes by ship sleeps,
and dreams of a house
in the clouds. It is
this one.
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
Round the house is
empty ground. A city
was to stand here. The
ships still come in
for it.
```

**The bed of that house** (`WARDED_BED_TEXT`, `player/interaction.rs:66`) says from now on: "It is made, and it is cold.
You sleep in this one elsewhere." The old text is false for one who came there awake, and nobody else comes any more.

### 5.3 The chat

| moment | line | unit |
|---|---|---|
| arrival 1, by ship | "You slept the whole way. This is not the harbour." | 3 |
| arrival 1, otherwise | "You sleep, and you know that you sleep." | 3 |
| 600 ticks after it, when he has opened no book | "There is a book by the window. It knows the way out." | 1 |
| 2 | "The same house. Somebody has kept the fire." | 3 |
| 3 | "There is a third flower by the path." | 3 |
| 4 | "The clouds have moved on. The house has not." | 3 |
| 5 | "Far out, a horn is blown." | 3 |
| 6 | "The bath is warm." | 3 |
| 7 | "Somebody has swept the doorstep." | 3 |
| 8 | "The moon has not risen any further." | 3 |
| 9 | "You dreamed of a bell, or it rang." | 3 |
| 10 | "Ten dreams, and ten flowers by the path." | 3 |
| later, in turn | the 4th, 6th, 7th, 8th, "You are back.", "The cake is still whole." | 3 |
| dreams 2 to 4, 10 ticks after he sees | "Use the bed again to sleep on, or just get up." | 3 |
| he wakes, and the night was skipped | "Good morning." | 3 |
| he wakes by day | "You are awake." | 3 |
| he wakes in the Nether | "You are awake. Here it is always the same hour." | 3 |
| he wakes at the spawn of the world | "You are awake, where it all began." | 3 |
| he fell | "You fell, and woke up." | 3 |
| he fell in the first dream | "You fell, and the house was there again." | 3 |
| the place that he picked is gone | "That place is gone. You wake in another." | 3 |
| a bed in the first dream | "You are asleep already. The bath wakes you." | 3 |
| `dream` in the dream | "You are asleep already." | 3 |
| things came back from the clouds | "Something lies on the doorstep.", once in 100 ticks at most | 1 |
| the new wings had no room in his bag | "Your new wings lie in the chest by the bed." | 3 |
| nor in the chest | "Something lies on the doorstep." | 3 |
| a command of the dream while a trip waits, or for a dead player | "You cannot do that now." | 3 |
| the disk refuses to write, on the way in | "You slept without a dream." | 3 |
| the disk refuses to write, on the way out | "You cannot wake yet: the disk refuses to write." | 3 |

## 6. The dimension

### 6.1 The rules

`DimensionType::AETHER`: heights `DimensionHeights::END` (layers 0 to 255), `sea_level` 0, `has_skylight` true,
`has_ceiling` false, `has_weather` false, `ambient_light` 0.0, `cloud_height` 192.0, the three monster fields 0, 0,
false, `coordinate_scale` 1.0, `ultrawarm` false, `fixed_time` true, `end_sky` false, `gravity_share` 1.0, `falls_hurt`
false, **`dream` true**. The new field `dream` is false in the other three. No two dimensions may have equal rules,
since `dimension_of` (`player/player.rs:3154`) finds the id by the value.

### 6.2 What hangs on `dream`

| place | rule in the dream |
|---|---|
| `world/world.rs` `tick_clock` | the game time goes on, the clock does not |
| `sky_darkening`, `is_raining_at` | 0; false in every dimension without weather |
| `player/player.rs:3087` `ruled_out` | true but for `DamageType::GenericKill`: no wear, no knockback but a blast's |
| `:2788` `apply_air` | he breathes |
| `Player::tick`, round `run_tick` | `food.exhaustion` after the tick is the smaller of its values before and after it |
| `player/interaction.rs:384` | first arm: any bed gives `SleepRequested`, warded or not; none explodes |
| `player/respawn_anchor.rs:99` | a use takes no effect; charging works |
| `mobs/item_entity.rs:262` | no item goes by its age |
| `game/session.rs` `spawnable_chunks`, `finish_ready` | nothing appears by itself; `populate_chunk` is not called |
| `Session::load_radius` (`session.rs:1046`), render settings of app and headless | `drawn_distance()`: at most 12 |
| `Session::simulation_distance` (`:1039`), and what `load_radius` takes from it | the setting, at most 12 chunks |
| `render` | section 4 |

`drawn_distance` must be used by the session AND by the renderer. `terrain_built` waits for every column of the
renderer's own distance (`renderer.rs:1796`), so two different answers would keep the loading screen of a world that is
opened in the dream for ever. The screen of a trip asks `near_built` (8.4) and would go. `load_radius_for`
(`session.rs:2818`) takes the larger of both distances, so the cap on one alone would still make, light and save up to
4,761 almost empty chunks with a simulation distance of 32.

### 6.3 The matches and the silent places

The compiler names: `dimension_id.rs` (5), `session/travel.rs:258` (panics as for the End), `session/link.rs:52`
(None), `session/provisions.rs:50` (None), `:130` (false), `session/stronghold_cmd.rs:43` ("none here"),
`stronghold_watch.rs:161` (as the End), `ready_plans` in `chunk_loader.rs` (R611; nothing to do), the match on
`ShipStock` in `fixed_stock.rs:62`, and the matches on `BookId`.

**Silent, to be done by hand; this is the check list of the review:**

- `DimensionId::ALL` (4 long, or code 3 does not open) and `BookId::ALL` (4 long, or `from_code` does not find 3).
- `portal_destination` (`travel.rs:553`): `(_, DimensionId::Aether) => None` as the first arm, or a portal block set by
  a command ends the game.
- `stand_of` (`session/books.rs:34`) ends in `other => panic!`. It needs the arm `ChestLoot::Ship(ShipStock::AetherBook)
  => (Some(BookId::TheAether), true)`, or everything compiles and the game ends when the chunk of the house is made, at
  the first dream. The test `r601_the_four_stocks_of_a_lectern_are_its_book` gets the fifth stock.
- `Generator::generate_terrain`, `decorate`, `biome_at` (`gen/generator.rs:196, 233, 363`), whose last case is land of
  the Overworld: turn the first two into a `match` over the dimension; `refuse_end` refuses the Aether too.
- All of 6.2.

A chunk of the dream that no part of the plan reaches is empty, with the biome `CherryGrove`. The generator of the dream
may have no `expect` on anything that a player can change, or the world would not open again. All other places ask for
their own dimension by name and are right as they stand (list in world.md, 1).

## 7. The spawn points

**What is kept** (`Homes`, in the player's file): each bed and each anchor that he made his respawn point, with the
day of the clock on which he used it last, at most 64; for a new one the one goes that was not used for the longest
time.

- `Player::settle(point, w)` takes the place of both assignments of today: `start_sleeping` (`player.rs:1035`) and the
  use of an anchor (`player.rs:2093`). So a bed counts as soon as "Respawn point set" is said, also by day.
- **One goes** when its block is gone: `Session::tick_homes`, once a second, looks at the homes of this dimension
  whose chunk is `Full`. `Player::respawn` stays, so a death says what it says today. An empty anchor and a blocked
  bed stay. On the way home from a dream, those go too whose finished map shows no bed and no anchor.
- **An old file** has its one respawn point as its only home, without a day, and `older` is true from then on. Other
  beds come when he uses them again; the screen says so (11.2).
- **A death** goes by `Player::respawn` alone, as today: point, charge, message, world spawn.

**The whole list**, `Session::every_point() -> Vec<WakePoint>`: first `Player::respawn` if there is one (`yours`, and
`asleep_here` when `level.dream.now` is `Some(DreamWay::Bed)`), then the other homes, the last used first, then the
spawn of the world, which is always there. No other record of the bed in which he fell asleep is needed: the click on
it has made it the respawn point, and nothing in the dream changes that.

**What he is shown**, `Session::wake_points() -> Vec<WakePoint>`: the same without the near doubles. Going down the
list, a home is left out when one that stays is in the same dimension and no more than 16 blocks away on every axis:
three beds in one house are one home, the one used last. One whose map says that it is gone hides nobody. The list
itself keeps all of them, so when the one that is shown has been broken, its neighbour takes its place.

**The first of them**, `Session::first_home() -> WakeAt`, for the bed of the house, a fall and `dream wake`: the first
of `wake_points()` whose `point_state` (10.2) is `Stands` or `Coming`, else the spawn of the world. So a bed that burnt
down long ago does not send him past five others.

**Where he stands** when he wakes: `waking_spot(&World, RespawnPoint) -> Option<Vec3>`, `None` only when the block is
gone. Else the spot that a respawn has, else the nearest free standing place within 3 blocks and 2 layers, else the
top of the block. In every stage a place does not count whose body box meets `Lava`, `Fire`, `Campfire`,
`SoulCampfire`, `Cactus` or `SweetBerryBush`, or whose floor is `MagmaBlock`, `Campfire`, `SoulCampfire` or `Cactus`:
`stand_spot` (`player.rs:3191`) asks for collisions only, and lava and fire have none. An anchor is asked for no charge
and none is spent, since nobody died.

## 8. Sleep and waking, tick by tick

### 8.1 The parts

`Drowsiness` gets `Dozing(t)`, only for one who knows the dream (9.4), and `Parting(t)`. **The first dream** is the one
in which `level.dream.dreams` is 1; the way home from it counts as part of it.

| stage | who | picture | sound |
|---|---|---|---|
| `Awake` | | clear | whole |
| `Dozing(t)` | in a bed of the land, t his ticks in it | clear until 64, black at 100 (R685; before, 0.8 at 40) | 1 to 0 over 100 |
| `Falling(t)` | aboard | as R604, 260 ticks | as R604 |
| `Black(t)` | on a trip, in or out | full, in the colour of the sleep | none |
| `Parting(t)` | he sleeps on in the bed of the house | white 0 to 1 in 20 ticks | 1 to 0 |
| `Waking(t)` | after either trip | from the colour to clear in 100 ticks (first dream) or 40 (later) | whole at once |

| how long he is held in the bed | first dream | later |
|---|---|---|
| in the dream | 30 ticks, then he rises | 10 ticks; then he lies until he steps, jumps or sneaks, 100 at most |
| at home | 30 ticks | 10 ticks |

`SleepAboard` (`session/sleep.rs:69`) gets `colour: Rgb` (black on the way in, FFFFFF on the way out) and, in the
place of `in_bed: bool`, `in_bed: Option<(BlockPos, Vec3)>`: the bed that holds him and where he then stands. Runtime
only. `keep_in_bed` runs while `in_bed` is `Some`, also in the stage `Awake`, and `veil` gives a colour as long as he
lies, also where all is clear, since it takes the place of the tint of waking (R603, `sleep.rs:101`). For the presses of
a sleeper, whom his own tick gives a still input, `tick_sleep` gets the `&PlayerInput` of the tick.

**One place sets out.** Whoever wants a trip writes `self.dream_trip = Some(DreamTrip::..)` and sets `Black(0)`. The
next `tick_sleep` makes it `Black(1)`, so that one full frame is shown, and `tick_dream_trip()?`, which the session
calls once a tick right after `tick_bath` (`session.rs:806`), sees a trip in `Black(1)` or later. It asks the disk
(`ask_the_disk`), and when that has answered it calls `begin_dream_trip()?`, some ticks later (R704, 8.5). A command so
has no error of the disk to report.

**He is held in between.** `trip_holds_him` (`sleep.rs:230`) also says yes while `dream_trip` is `Some`, so nobody steps
off a deck or takes a blow in that time. From the tick on in which the disk is asked he is `sheltered` too (8.4), his
bag does not open, and the HUD is gone from the colour. One who is dead by then makes no trip. `end_sleep` clears
`dream_trip`.

**Two that would wait for each other.** `go_on_sleeping` stands still behind the loading screen, and `land_in_house`
waited for 60 ticks of black. R604 stayed in the End and had no loading screen; a change of dimension has one, and it
goes only when no arrival waits. So the new landings ask for no least time in the black. After a landing he is ticked
behind the loading screen and would rise from the bed, so `keep_in_bed` runs there too, without counting.

### 8.2 From the bed into the dream

Conditions as today, all in `Player::start_sleeping`. For one who does not know the dream (9.4) the bed is what it is
today. L is the tick in which the land of the arrival is there, W the first tick without the loading screen.

| tick | what happens | on disk after it |
|---|---|---|
| 0 | he lies; `begin_save` when he knows the dream | a save begins, 2 ms a tick |
| 1 to 99 | "1/1 players sleeping", `Dozing`. Sneaking or a blow wakes him, it clears in 20 ticks | that save closes |
| 100 | deep sleep: `night_skip` does not end the night; `Black(0)` with `Into(DreamWay::Bed)` | |
| 101 | he is out of his bed, held and sheltered; the disk is asked (8.5) | **S1** begins |
| T | S1 is whole, some 10 ticks later (R704): the trip, one tick of 10 to 30 ms (reckoned) | **B1** begins: the land behind him, level, player |
| T + 1 on | loading screen, black, no words; the dream loads, 1 to 2 s (worked out) | B1 closes, and the maps begin (10.2) |
| L | ring 2 round the bedside is `Full`: `land_in_dream` | **S2** begins |
| W | `Waking(1)`; `dream_begins(first)` | S2 closes about here |
| W + 10 or 30 | he may get up, or sleep on | |
| W + 40 or 100 | his eyes are open, the line of 5.3 is told | |
| W + 60 | the horn, far out | |

`land_in_dream`: `wake_in(bed)`, face west, `Waking(0)`, sound whole, `level.dream.dreams += 1`, the flower of that
number, the food, the wings that he is owed (8.3), `begin_save`. With a sleep percentage over 100 he dreams as well,
and wakes in the same night (8.4, step 3).

**The food.** After a dream that began aboard, an empty chest is filled as today (`refill_food`, `harbour.rs:221`).
After any other dream an empty chest gets one breakfast: 2 bread and 1 apple. A chest that is not empty stays as it is.
What the house was built with is there the first time in any case. So a bed each night is no source of food.

### 8.3 From the ship into the dream

"Your eyes are heavy.", 260 ticks, the save at 200: all as today. At 260 `Black(0)` with `Into(DreamWay::Ship)`. The
next tick does the steps of 8.5, of which step 3 belongs to the ship and is asked of the voyage, not of the trip:

- He is aboard the ship of the voyage and she is `Sailing`: `dock_ship`, `open_cabin`, `take_new_wings`.
- He is aboard her and she is `Docked`: `open_cabin`, `take_new_wings`.
- Else, on foot, in another dimension, or aboard a ship that is still waking: none of the three. `dock_ship` panics
  there (`sleep.rs:183` to `:188`). So `dream` and `ship house` typed anywhere are safe.

- **The cabin**: today the door opens only at the quay (`ship_scene.rs:234`), where he woke beside her. Now nobody
  would ever see her docked, and the book of the third stand would be out of reach. `open_cabin` calls `dress_cell`
  with `true` for both halves of `cabin_door()` (`ship_scene.rs:309, 413`). A door that is open stays open, also at
  her own pier.
- **The wings** must change hands here: loom and docks are not loaded when his eyes open. With no room in his bag they
  leave the loom all the same, and `level.dream.wings` counts them (a loom makes nothing but a new Elytra,
  `wing_loom.rs:87`, so a number is enough). `land_in_dream` lays them into the chest of gear, or on the doorstep when
  that is full, and sets the count to 0. "Your new wings lie in the chest by the bed."
- When the disk refuses (8.5, step 2) nothing has changed hands yet: his eyes open again and he grows tired anew. She
  lies one tick short of the end meanwhile, and as long as the disk is asked.

### 8.4 Out of the dream

**The bath and the pool**, `tick_bath`. In the dream the water of both counts, in the End that of the bath alone.

| | first dream, and the bath in the End | later dreams |
|---|---|---|
| splash; light | tick 1; tick 20 | tick 1; tick 10 |
| white | in 40 ticks | in 20 ticks |
| the screen opens, out of the full white | tick 60 | tick 30 |

The world goes on, and he is held where he stands in the water, or the pool would carry him over its side: he cannot
leave it while he chooses. The screen opens only when no other one is open; behind the loading screen, the chat or a bag
it waits in the white. He closes it, or something else takes him out of the water, a command or his death: the white
clears in 10 ticks, and the bath counts again after he has left the water, or when he has stood in it for 100 ticks
more, so nobody waits in it for ever. He picks: the screen turns white in 0.5 s, calls `wake_at(at)` and stays white
until the trip begins in the next tick, so that no HUD stands on it. When the disk refuses the trip, the screen goes.

**The bed of the house.** In the first dream any bed there says "You are asleep already. The bath wakes you." From the
second dream on there are two ways, and both are `Parting(0)`, 20 ticks, then `wake_at(first_home())`:

- **He sleeps on.** While he still lies in the bed in which he woke, from W + 10 on, a press of the use button.
- He lies down in it again, or in any bed that he has put there.

**The fall**: he does not fly (`abilities.flying`), stands on nothing, and his feet are under 204: the picture is
white by `(204 - y) / 10`, the wind rises. Under 193, whether he stands on something there or not: in the first dream he
is set on the doorstep, in the white, which clears in 10 ticks, with "You fell, and the house was there again."; from
the second dream on `wake_at(first_home())`. From the lawn that takes 24 ticks. Who digs a cave in the island stands in
it and sees clearly; no ground of the plan lies under 193.

| tick | what happens | on disk after it |
|---|---|---|
| P0 | `wake_at(at)`: `Black(0)`, white, `DreamTrip::Home(at)`; he is held | |
| P1 | the disk is asked (8.5) | **S3** begins: in the dream, in the bath |
| T | S3 is whole: the trip, one tick (R704) | **B3** begins: the dream behind him, in the bath |
| then | loading screen, white, no words; the land loads | B3 closes |
| L | ring 2 round the point is `Full`: `land_awake` | **S4** begins |
| W | the eyes open: 12 chunks round him are drawn (below) | S4 closes after some ticks |
| W + 20 or 40 | he stands beside his bed | |
| W + 40 or 100 | all is clear | |

**The eyes open before all of the land is there.** At 32 chunks the whole land takes some 7 s (worked out). In
`sync_screens` (`game.rs:1978`) a loading screen with a colour is over when `spawn_ready` holds and the app has said
that the land near him is drawn: `Renderer::near_built(12)`, which asks `TerrainGrid` whether each column within
`min(12, render distance)` chunks of the eye has all its sections (`column.done == layers`), and each ship in the list
too. The share of `terrain_progress` would not do: a section of air counts as done as soon as its chunk is there
(`terrain_grid.rs:419`), so a threshold is reached before one mesh exists. The rest comes in behind the white that
clears and after it, under the budget of play. For all other loading screens the rule stays.

**Nothing reaches him until his eyes are open.** `Player::sheltered`, runtime only, set by `set_out_home` as soon as the
dimension has changed, since the creatures round his bed are ticked while he still waits for the rest of the land; again
by `wake_elsewhere`, whose change of dimension ends it, and by `land_awake`. While it is set, `hurt` (`player.rs:686`)
gives `nothing` for every kind that does not `bypass_invulnerability`, so `/kill` and the void still work. He picks up
nothing, no arrow and no bolt of lightning meets him (`is_tangible`), and no creature notices him (`Mob::notices`), so
none walks to him and no creeper blows up his bed behind the white. It ends when the stage becomes `Awake`, also when
the disk refuses a new trip (`uncover`), with a death or a change of dimension, and at once when he strikes or uses
something while he is not in bed, so that it is no shield in a fight. Without it a creature that was left at an anchor
could strike him from its first tick on until 40 to 130 ticks after his landing, and he could not see or answer it.

`land_awake(at, by_ship)`:

1. The place: `waking_spot` for a home, `world_spawn_spot` or the spawn cell for `WorldSpawn`. **`None`**: that home is
   forgotten, `respawn` becomes `None` only when it is that same dimension and cell, the line "That place is gone. You
   wake in another.", and he goes on to `first_home()` of the list that is left: a new `Landing::Wake` for it is set
   first, and then the dimension changes if it has to (`respawn.rs:96` to `:105` does it in this order, so that
   `save_all` does not write him at this focus). Each try takes one home away, and the spawn of the world is always
   there, so it ends. Until it has ended the files hold S3: the bath.
2. `entities.free_bed`, `player.settle(point)`. For `WorldSpawn`: `respawn = None`. The other homes stay.
3. `end_the_night`: when `sky_darkening() >= 4` and `sleep_percentage <= 100`, `World::skip_night`. That is the
   condition under which one can fall asleep; who wakes by day changes nothing.
4. A bed: `wake_in(bed)`, held, then the spot, with the angle of the point. An anchor or the spawn: he stands there. He
   stays `sheltered` (above).
5. `renew_kits_at_bed` only when `by_ship`: that takes the place of today's return from the End. Never after a dream
   that began in a bed or with a command, whatever he picks: with two beds in one stronghold each night would give a
   kit, since `provisions.rs:129` asks only whether the block lies in the bounds of the plan.
6. The line of 5.3. `begin_save`, at the spawn of the world too.

### 8.5 The trip itself: `tick_dream_trip`

In this order, and `Into` and `Home` go the same way. Until R704 all of it happened in one tick, which wrote the world
twice and waited for it both times: 1.4 to 2.8 s without a frame by the owner's logs of 28 December. Now steps 1 and 2
begin in the first tick of the full colour, the frames go on while the disk takes the world, and steps 3 to 6 are the
one tick after that. Without a chunk budget, in a headless run and in most tests, it is one tick still.

1. **Hands empty** (`empty_hands`). The body of `wake_in_house` (`sleep.rs:199`) without its save: `close_menu`, sign,
   book; `wake_up` (the bed is freed before its chunk is written); leave the boat; no mining; no pearls; `hush`. From
   here on he is `sheltered`.
2. **Ask the disk** (`ask_the_disk`). `save_retry_in = 0`, `begin_save()`. `save_schedule` goes on with that save, up to
   10 ms a tick, and no land is made meanwhile (`is_leaving`), or there would be more to write with every tick. The trip
   begins in the first tick in which nothing is being saved, hardly any light is left to spread and the plans of the
   other side are drawn (`may_leave_for`; R720). If `save_retry_in` is over 0 then, the disk has refused: `dream_trip =
   None`, the stage is `Awake`, and he does not go.
   *Into from a bed*: the night is ended as before, "You slept without a dream." *Into by a command*: the same line, and
   the night stays. *Into from a ship*: nothing more.
   *Home*: "You cannot wake yet: the disk refuses to write."; the bath counts as closed; one who fell or is under layer
   204 is set on the doorstep. Nothing has changed hands by then, so nothing has to be taken back. The save of tick 0
   (8.2) keeps this one short: only what has changed since is copied. It takes 0.5 to 0.8 s all the same, since each
   region file that it touches is written anew as a whole.
3. **From the ship**: 8.3.
4. *Into*: `level.dream.now = Some(way)`. From here on every save leads into the dream. When step 3 did something, the
   level and the player go to the save thread before the land (`WorldSave::lead_with`). The loom on the disk is that of
   step 2 until then, so a crash after them finds the wings in his bag or owed, and at worst once more in the loom.
   *Home*: the homes go whose finished map shows that they are gone (section 7).
5. `set_out(to, Arrival { landing: Landing::Dream or Landing::Wake(at, by_ship), .. })` (`travel.rs:236`), whose
   `switch_dimension` hands the land that he leaves to the save thread, with the level and the player of this moment,
   and does not wait for it (`write_behind`, R653). `by_ship` is `level.dream.now == Some(DreamWay::Ship)`.
6. Only now `Black(2)` and the colour again: `switch_dimension` begins with the end of a sleep, which sets `Awake`.

It runs at the end of the tick. `tick_portal` and `save_schedule` after it begin nothing while an arrival waits.

**What may change while the disk is asked** (between the closing step of S1 and step 3). The land lives on: creatures
walk, a fire burns, a loom may finish its wings. All of that is in the land that B1 writes. What changes after its copy
and before the closing step of S1 is in S1 (R585). Between him and the land nothing moves: he is not ticked, nothing
meets him, his bag is shut. So the player of S1 and the land of B1 belong together, and so do the player of B1 and the
land of S1, but for the wings, and those are the matter of step 4.

**When the disk refuses after he has gone.** The answer comes while he waits for the house, or later. He dreams, and the
game goes on: "Failed to save" in the chat, and the next save comes with his landing. The land that he left waits in
memory, and `WorldSave` keeps the level and the player of the moment of leaving beside it (`Parting`). That land is
never written without the two, whoever writes it: the save of the landing, which has newer ones, or the end of the
session in the middle of the trip, which has none. Were it written alone, a stack that he had taken out of a chest since
the last whole save would be nowhere. With the wings the two go before it in every later try as well. The maps wait
(10.2), and he can wake at every point.

**A crash after each write.** `S1` is the save of step 2, `B1` what step 5 writes behind him; the save thread does its
work in the order in which it is given it, and each file goes in one step. Home it is the same with S3 and B3, without
the first two rows of the wings.

| the last thing on the disk | what opens |
|---|---|
| the files of before S1 | what had been before he lay down, or dozing; he sleeps again |
| S1, its chunks | in bed; the land is newer than he by some seconds in which he only slept |
| S1, its level, then its player | he stands by his bed, awake, and the night waits; aboard: on deck, and he grows tired anew |
| *with wings*: the level of step 4 | the dream; the wings are owed, or still in the loom |
| *with wings*: the player of step 4 | the dream; the wings in his bag, and once more in the loom |
| B1, its chunks | as before it: by his bed, or in the dream with the wings; the loom is empty now |
| B1, its level | the level leads into the dream; his bag is that of S1, which is the same |
| B1, its player | the dream: he wakes in the house |

**The end of the session** in the wait saves the world as ever, and he stands by his bed when it opens. In the black
behind the trip `close` waits for B1, and writes it when the disk had refused it.

**What `switch_dimension` gets.** At its beginning `finish_saving()?` when a save is under way, which no trip of the
game lets happen any more, `stop_choosing()`, `forget_lands()`. It drops an arrival that is `Dream`, but keeps one that
is `Wake`, which only step 1 of `land_awake` can have set. After its save and right after its new world:
`guard_aether()` when `to` is the dream (before any land is asked for), `player.dreaming = to == Aether`, and
`level.dream.now = None` when it is not. So every way out ends the dream: bath, bed, fall, death, command. A death drops
both landings (`end_sleep`); `trip_holds_him` lets a dead man be ticked for both. While B3 is still being written
`wake_elsewhere` waits, and asks again in the next tick, before it goes on into another dimension. No land is made
meanwhile (`may_go_on`): it would bring new light in each tick, and he would wait until all of it is there.

**Land that did not change is not written again** (this helps every portal and every flight too). Today each chunk that
leaves the world is encoded and written, 4,761 of them at 32 chunks, whether it changed or not, and that is most of the
1.6 s that such a trip took by the figures of R585.

- **A bare chunk** holds nothing but blocks, light and biomes: no block entity, no scheduled tick, and the entity blob
  of a chunk without entities (`encode_ids(&[])`, `mobs/entity_store.rs:1653`).
- The session keeps `kept: PosMap<ChunkPos, u64>`: for a chunk that lies bare in the files just as it is, its
  `Chunk::changes()` (`world/chunk.rs:218`) of that moment. `adopt` sets it for a bare chunk that comes from a file and
  not out of the queue (`dirty` is false), without unknown names, right after it is put into the world. `copy_chunk`
  sets it for a bare one, and takes the entry away for any other. A refused save takes away the entries of its chunks
  (`give_up_save`), and a notice of the save clears the whole list, since a region file may have been set aside. Light
  raises that number (`chunk.rs:206`, `light_engine.rs:465, 725`); a block or a biome that is written sets `dirty`
  (`chunk.rs:157, 271`), and not each of them raises the number. So both are asked.
- `unload_chunk(pos) -> Option<ChunkCapture>` calls `capture_unload` and gives `None` when all of this holds: no save is
  under way (`self.saving.is_none()`), the chunk was not `dirty`, `kept` has just its number, and the capture is bare.
  `kept` loses the entry in any case. What came and went in between does not matter then, so no mark of the entity
  store is needed: a chunk that was copied with a creature in it has no entry, and is written.
- `unload_far` (`session.rs:1465`) calls it, and counts its chunks by itself: it cuts its list by `captures.len()`
  today, which is no longer the number of chunks. `switch_dimension` takes all land at once (`unload_land`, R720) and
  asks the same question of each chunk (`needs_a_file`).
- `finish_saving` must come before the first capture in `switch_dimension`. A save under way whose write is refused
  marks its chunks as changed again (`give_up_save`, `saving.rs:337`), but only those that are still loaded.
- `capture_unload` stays, and `unload_chunk` calls it. `capture_unloads` is for the tests alone.

**The warning of lag.** A tick that took 1 s makes 20 due, and the game says "Cannot keep up: 22 ticks behind"
(`game.rs:598`, `tick_stats.rs:15`). In `Game::tick`, when `Session::travels` has changed, `leave_out` (`game.rs:583`)
gets the time of that tick: the world stood still in it. It is short now, and the rule stays. The ticks of the wait are
ticks like all others.

### 8.6 How long a night takes

Worked out, not measured, at 32 chunks, from the second dream on, until he stands beside his bed:

| seconds | lying | write, load | in the dream | write, load | rising | sum |
|---|---|---|---|---|---|---|
| he sleeps on | 5.0 | 0.4 + 1.5 | 0.5 held, 0.5 for the hand, 1.0 `Parting` | 0.3 + 1.5 | 1.0 | 11.7 |
| by the bath | 5.0 | 0.4 + 1.5 | 1 rising, 3 walking, 1.5 bath, 1.1 for the pick, 0.5 white | 0.3 + 1.5 | 1.0 | 16.8 |
| today | 5.0 | | | | 0.5 | 5.5 |

Both ways need one more click than today.

A test adds up the ticks of our own staging, without loading, walking and aiming: at most 80 for him who sleeps on (10 +
20 + 40), at most 110 by the bath (20 + 30 + 6 + 10 + 40).

## 9. Saves, old worlds, death, commands, Creative

### 9.1 What is written

- **Level**: `LevelData::dream: DreamRecord`, behind the tag **0xCA**, after the End record (0xC9) and before the
  stronghold record, which stays last (`save/level_data.rs:158`). Written only when it is not the default. `u32
  dreams`, `u8 now` (0 none, 1 bed, 2 ship, 3 command), `u8 wings`.
- **Player**: behind the two bytes of R539 (`player/player_codec.rs:128`): tag **0xD1**, `u8` flags (1 `dreaming`, 2
  `older`), `u32` count, then for each, oldest use first: position (12 bytes), angle `f32`, dimension `u8`, kind `u8`,
  `bool` and, if true, `u64` day. Read by `r.peek() == Some(0xD1)`. Later fields come behind tags of their own. **It is
  written only when it says something new**: he dreams, or his homes with the mark `older` are not just what a file
  without the tail is read as. So an old file keeps its bytes until he uses a bed or an anchor, and one whose only old
  home is found gone gets the tail too.
- **Reading an old file**: with a respawn point and without the tag, that point is the only home, without a day, and
  `older` is true. A file of this version never looks like that, since each use gives a day.
- **Chunks** of the dream under `the_aether/`, by the code that exists.
- **An older build and such a world.** It refuses code 3 and both new tails. The two files fall back each for itself
  (`world_save.rs:672`), so after the first save with the new tail it would take the new level and the new chunks with
  the bag of `player.dat_old`, and things would be there twice or gone. Therefore `WorldSave` sends the player's record
  twice when the tail is written for the first time (it remembers whether the file that it read had one): then
  `player.dat_old` has it too, and the older build refuses the world instead. **So a world is closed to older builds as
  soon as a bed has been used in this version, dream or not.** The lead makes a copy of the owner's world
  (`SaveLayout::backup_world`, `save_layout.rs:196`) before he plays it.

### 9.2 Opening

`Session::create` reads the player BEFORE it chooses the dimension:

```rust
let asleep = level.dream.now.is_some() || level.dimension == DimensionId::Aether;
let dimension = if asleep || player.dreaming { DimensionId::Aether } else { level.dimension };
```

- `player.dreaming`: he is where his file says, awake.
- Not `dreaming` but `asleep`: his place is one of the land. He is set to the bedside with `sleep = Awake`, a
  `Landing::Dream` waits, `Black(2)`: he lands in the bed. One who is dead is set there too and gets no arrival; his
  respawn leads out of the dream.
- **In both cases, when the dimension is the dream**: `player.dreaming = true`, `level.dream.now` stays or becomes
  `Some(DreamWay::Command)` when it was `None`, and `level.end.voyage = None`, since the ship on which he fell asleep is
  back at her pier. Without the first of these every later save of that dream would write a place of the dream with
  `dreaming` false: he would be put back into the bed each time, with a new flower, and a crash between level and player
  of S4 would set him down in the land at (7, 212, -4), high in the air.
- `guard_aether` runs here too.

### 9.3 Left or crashed at any moment

The files of a save are written in the order chunks, level, player, each in one step (`save/world_save.rs:377`).

| moment | what opens |
|---|---|
| dozing; in the black before S1 is whole | in bed or aboard; he sleeps again |
| in the black after S1, before step 4 of the trip, or left there | by his bed or aboard, awake; the night waits (R704) |
| after the level of step 4 (from a ship) | the dream; the wings are owed, or still in the loom at her pier |
| after the player of step 4, until B1 is whole | the dream; the wings at worst twice, never gone |
| from a bed: B1 not whole, only chunks | by his bed; he sleeps again |
| from a bed: B1 without its player | the dream, with the bag of S1, which nothing has changed since |
| in the black after B1, or left there | the dream: he wakes in the house, and `dreams` rises once |
| in the dream, screen open, falling | the dream at his place; the bath counts anew |
| S2 without its player | the level says Aether, he is not `dreaming`: the bedside |
| white, before or after S3 and B3, until S4 closes | where he set out: in the bath, the bed or the fall; the night ends once |
| S4 without its player | he is `dreaming`, which wins over the level: the bath; it is morning already |

Nothing is lost, nobody is stuck. A damaged chunk of the dream is set aside and made anew (R54), house and bed
included.

### 9.4 Old worlds

**He knows the dream** (`Session::knows_the_dream`) when `level.dream.dreams` is over 0, or when `house_stands()` says
yes (`harbour.rs:173`): the level holds the chunks of the house at the harbour in its list, so he has been there, in his
bed by ship. For the owner "from then on, whenever you sleep in a bed" has begun with that voyage. So in his present
world the next night in a bed is his first dream. A world without either waits for its first voyage, or for `dream`.

| where he is when this version first opens his world | what happens |
|---|---|
| in the land, awake or in bed, and he has been at the harbour | the next sleep, or this one, is his first dream |
| in the land, and he has never been there | nothing; the night is skipped as before |
| in the End on foot, or in the house at the harbour | nothing; that bath leads to his respawn point, without a screen |
| aboard, waking or sailing | she sails on; at the end he wakes in the dream for the first time |
| aboard or ashore, docked | she lies there until he leaves, as today |
| dead | the death screen, as today |

**The harbour in the End keeps its house**, in old and new worlds, its chests, fire, wards and bath, with the new text
of its second book and of its bed (5.2). His things may lie there, and the ships sail to it. Nobody wakes there any
more. It goes with the City.

### 9.5 Death, commands, Creative

- Only `/kill` kills in the dream. He respawns by his point, as anywhere, and is out of the dream. His things lie
  where he died and do not age.
- `dream` (level 2, as `ship`): from anywhere into the dream; it counts as a dream, so beds lead there from then on.
  In the dream it answers "You are asleep already." and changes nothing.
- `dream wake`: home, to `first_home()`. Outside the dream it fails with "You are awake."
- `dream rebuild`: writes the plan into its loaded chunks anew and fills containers without contents, as `ship rebuild`
  does (`ship_cmd.rs:178`); it is how a changed island reaches a saved world. Outside the dream it fails.
- `dream status`: record, homes, stage. `ship house` does what `dream` does.
- `dream`, `dream wake` and `ship house` refuse while an arrival or a `dream_trip` waits, and for a dead player.
- `/tp` under the clouds is a fall. Portals of any kind do nothing there. `/time` sets the clock of the land.
- Creative and Spectator: beds, bath and rules are the same; who flies does not fall. He can break warded cells as
  little as elsewhere.

## 10. The maps

### 10.1 What a map holds

`LandMap` (haiku_world): the 12,853 columns within 64 blocks of a point; it needs 62 to 69 chunks. One `LandTop` for
each.

- **From above.** `top` is the block at `height(WorldSurface) - 1`. A block that stops a body comes before its water: a
  waterlogged slab is a slab. A fluid: `depth` is the distance to `height(OceanFloor)`, `ground` the block there, `y`
  the surface. A block that stops a body (`StateFlags::MOTION_BLOCKING`): `y` is its layer, `ground` is `top` for a
  `FULL_CUBE`, else the first full cube within 4 cells under it. A plant, a rail, a torch: `ground` is the first block
  within 4 cells under it that stops a body or is a fluid, `y` the layer of that.
- **With a ceiling (the Nether).** The land is cut open at `eye`, 6 blocks over the point, never above layer 126
  unless the point lies over the roof. Open at `eye`: down to the first floor or lava. Solid: up at most 24 cells to the
  first open cell, under the roof not above layer 126, and the ledge there is shown. Neither: `rock`, a dark plateau.
- `depth_of_point` is 0 unless more than 12 cells that stop a body lie over the point in its own column. Then it is the
  distance to the surface. It is 0 in land that is cut open.
- `mark` is the block at the point itself, `None` when its own chunk was not there or could not be read.

### 10.2 Reading

`LandReader` (haiku_save) goes through `RegionPos::of`, `DimensionId::folder`, `RegionFile::read`, `payload`,
`check_payload` (`region_file.rs:90, 151, 176`), `ChunkRecord::from_bytes` and `decode(0, c)`. It writes nothing, sets
nothing aside, and keeps the last region open. A chunk that is missing or damaged leaves its columns empty: they are
cloud.

`LandMaps` (haiku_game): ONE thread for a dream, begun when a world opens in it, and else as soon as the land that he
left is on the disk (`poll_lands`, `WorldSave::holds_other_land`; R704), which is before his eyes open as a rule. All
other dimensions are on disk then and do not change while he dreams. As long as the disk refuses that land there are no
maps: they would show him a bed that is gone. It goes through `every_point()`,
those of `wake_points()` first, and sends each map when it is whole. A flag ends it between two chunks (3 ms). A map
takes 0.16 to 0.23 s of the thread (worked out from R584) and 200 kB of memory.

**What a map says of its point**, `PointState`, by `Session::point_state(&WakePoint)`:

| state | when | what follows |
|---|---|---|
| `Coming` | there is no map yet | he can wake there; the fall and the bed take it |
| `Stands` | `mark` is a bed or an anchor, or the point is the spawn of the world | |
| `Gone` | `mark` is another block | he cannot wake there; the home is forgotten when he leaves |
| `Unread` | the map is finished and `mark` is `None` (region missing or damaged) | only he himself may pick it |

### 10.3 Painting: `island` (haiku_render)

A `PackImage` of **129 by 144 texels** with holes, one texel to a block, never smoothed.

- **View**: a column dx east and dz south of the point stands in column `64 + dx`, row `72 + floor(3 * dz / 4) -
  lift`, `lift = clamp((y - middle) / 4, -6, 12)` to the nearest row, `middle` the median of the heights of the map. For
  each dx from the south rim to the north one, with the highest row painted so far: the top, and under it the side. The
  land is kept flat on purpose, so that he can find a place again: in a trial on made hills with a wood 70 of 100
  columns are seen, 64 with the heights twice as large, and 75 is the most that this view can show. Height is told by
  the colour.
- **Rim**: a circle of 61 blocks, bent by up to 2.5 with `GradientNoise::sample2` from one fixed seed.
- **Colours**: `MapColours` keeps for each `BlockId` the `average` of its picture from above and of its side
  (`TextureId::for_face(block, Direction::Up or North, None)`). Where `TextureAtlas::is_tinted` says so, times the
  tint of the biome (`MeshBuilder::biome_tint`, `mesh_builder.rs:1366`, moved into `biome_tint.rs`, no value changes).

| part | colour |
|---|---|
| ground | the mean of `ground` from above |
| a plant, snow, a carpet | the ground, mixed toward the mean of `top` by its cover, by 0.35 at least |
| water | the ground, mixed toward the tinted water by `min(0.92, 0.50 + 0.07 * depth)` |
| lava | its own mean, never shaded |
| slope, not on fluids | times `1 + 0.055 * clamp((y - y_west) + (y - y_north), -4, 4)` |
| height; grain | times `1 + 0.010 * lift`; times 0.97, 1.00 or 1.03 by `mix64` of the column |
| sides | mean of the side of `ground` (leaves: of `top`), times 0.72 in the first row, 0.60 below |
| rock (Nether) | mean of `top` times 0.42, its side times 0.30, raised by 2 rows |
| hanging earth | 3 rows of the side of the ground, then stone (Nether: netherrack) times `0.62 - 0.012 * row` |
| rim | from 52 blocks on toward the mist F1F4FD by up to 0.55; at the back clear over the last 4 blocks |
| land nobody has seen | the mist times 0.94 to 1.00, 0 to 3 rows high, both by the noise |

The hanging earth is `23 * (1 - (dx / 64)^2)^0.7` rows long with 2 rows of noise, **and never longer than what is left
of the picture**: `min(that, 142 - first row)`, worked out before its alpha. Where the south rim lies low it would else
be cut off in a straight line. From 0.4 of its length on it mixes toward the mist, with alpha `255 * (1 - t * t)` over
that part. No map yet: the whole island is a bank of cloud with its light.

- **Light** at the point, painted last. **His house stays free**, since it is what he knows the place by, and on a small
  card it is no larger than the light would be: `roof` is the highest row painted in the columns 60 to 68 by land from 8
  blocks north to 8 south of the point, or by the part of his house that goes on farther north. His house (`house_of`)
  is the roof over the point and all that is joined to it within 12.5 blocks, where it lies more than one layer over the
  point and over the middle layer of the ground within 24 blocks. A beam one texel wide, with half its strength on both
  sides, begins at row `roof - 4`, goes 16 rows up, not over row 2, and fades upward. A thin ring lies on the ground:
  each row of a slice that shows a column 11.5 to 12.5 blocks from the point is mixed toward the light by 0.5, but for
  the columns of his house. Of level land four blocks share three rows; the ring goes over a shared row too, or it would
  have gaps, unless the southern column is his house or more than one layer higher. No star and no glow on the point. A
  bed FFE7A0, an anchor E7A6FF, the spawn C9F4FF. For `depth_of_point` over 0 there is the ring and no beam: a star of 5
  by 5 texels with a glow of radius 6 hangs in the earth, in row `124 + min(14, depth / 6)`, but always inside of the
  earth, which ends sooner or begins later where the south rim lies high or low. Dots of light lead down to it in every
  third row from the land 13 blocks south of the point on, just outside the ring, so that his house has none.

One picture costs under 1 ms on the main thread (estimate). The app paints one a frame, only those in view, and keeps
them while the screen is open.

## 11. The screen

No panel, no frame, no grey button. The sky of section 4 turns behind it; the world is not drawn meanwhile. Text is
dark blue ink, 26304F, without a shadow: contrast 9 to 1 on clouds and horizon, 4 to 1 at the heading (calculated).
All text of the screen is plain ASCII. It must feel like the dream and not like an options menu.

### 11.1 Layout, in canvas units, W by H

| part | place |
|---|---|
| heading "Where will you wake?" | centred, y 8, scale 2 |
| the line of an older world (11.2) | centred, y 27, scale 1; left out where it is wider than W - 16 |
| field of the islands | y 36 to H - 36, 16 free at each side |
| large card | 276 by 320: picture 258 by 288 at (+9, 0); name, scale 2, at +290; line, scale 1, at +308 |
| middle card | 210 by 232: picture 194 by 216 at (+8, 0); name at +212; line at +222, both scale 1 |
| small card | 144 by 168: picture 129 by 144 at (+7, 0); name at +146; line at +156, both scale 1 |
| size | the largest with which all points fit without scrolling, else small |
| columns | `(W - 32) / card width`, no more than there are points, centred; every row begins at the left |
| hanging | every second column hangs 10 lower where the field has room for it, and always when it scrolls |
| rows | without scrolling in the middle of the field, with the hanging counted; else from y 36 on |
| last offset | `rows * 168 + 10 - field height` |
| sentence about an island | centred, y H - 34, scale 1 |
| "Wake here", "Dream on" | 100 by 16 at (W / 2 - 102, H - 20) and (W / 2 + 2, H - 20) |
| dots, one a row, when it scrolls | 3 by 3, x W - 9, 8 apart, or closer where the field has no room, round H / 2 |

**Texels stay whole.** The painter takes the smaller of `floor(width * GUI scale / 129)` and `floor(height * GUI scale /
144)` of the picture, 1 at least, as screen pixels for a texel, and puts the picture in the middle of its rectangle. At
the owner's 1,920 by 1,080 (canvas 960 by 540, scale 2) that is 4, 3 and 2.

**The picked island comes nearer.** On small cards, where the field is 232 high at least, the picked island is drawn as
a middle card round the middle of its own, held inside the canvas and the field, after all others, with a strip of white
at 0.6 behind its two lines. A click still goes by the cells of the field, so what lies half under it can be picked.

| canvas | points | cards |
|---|---|---|
| 960 by 540 | 1; 3 | large: (342, 105); (66, 105), (342, 115), (618, 105) |
| | 4 | middle: (60, 149), (270, 159), (480, 149), (690, 159) |
| | 8 | middle: x 60, 270, 480, 690, y 38 and 270, no hanging |
| | 9 to 12 | small: x 48, 192, 336, 480, 624, 768, y 97 and 107, then 168 more |
| | 20 | small: the same x, y 36 and 46, then 168 more a row, offsets 0, 168, 214 |
| 640 by 360 | 1; 2 | middle: (215, 59); (110, 59), (320, 69) |
| | 3 | small: (104, 91), (248, 101), (392, 91) |
| | 20 | small: x 32, 176, 320, 464, offsets 0, 168, 336, 504, 562 |
| 320 by 240 | 1; 2 | small: (88, 36); (16, 36), (160, 36), no hanging |

An island that crosses the edge of the field fades out over 24 units, and its words are left out.

```text
|                                      Where will you wake?                                      |
|                                                                                                |
|             ~~~~~~~~~~,,~~        |       ~~,,,&&&&,                &&&&&&&&&,,,~~             |
|           ,,~~~~~~~,,,,,,,,,,     |   ~~~,,,&&&&&&&&,,,,         ,,,,,&&&&&,,,~~~~~,           |
|        &&,,,,~~~,,,&&&&&&&&,,,,,   ,,,,.........&&,,,~~~~~~   ,,,~~~~~~~~~~~~~~~~~~~,,,        |
|        ,,,~~~~~~~,##&&&&,,,~~~~   ,,~~~.,,##,,,.~~~~~~~~   &,,,~~~~~,,,#,~~~~~~,,,&&           |
|         ::,,,,,,,,&&&&&&,,~~~:      &&&,.........,,,,,,      :~~~~~~,,,,,,,,,,,,,::            |
|            :::::::::::::::::          :::::~~,,,,,,:::::          :::::::::::::::::            |
|              Cherry Grove                 ::::::::::               Where you began             |
|           you lie here, asleep            Deep Ocean                                           |
|           You lie asleep in the Cherry Grove, 340 blocks east of where you began.              |
|                                      Wake here  Dream on                                       |
```

### 11.2 The words

The name is the biome, and "Somewhere" while there is no map. The spawn of the world is always "Where you began", and
has the biome or "Somewhere" as its line.

| | island | line |
|---|---|---|
| 1 | where he fell asleep | "you lie here, asleep" |
| 2 | his respawn point after a voyage or a command | "your bed", "your anchor" |
| 3 | another bed | "1240 blocks north-east" |
| 4 | a bed deep down | "deep under the ground" |
| 5 | an anchor | "in the Nether" |
| 6 | an anchor, no charge | "its light is weak" |
| 7 | the spawn of the world | the biome |
| 8 | `Gone` | "nothing is left here" |
| 9 | `Unread` | "nobody can say" |
| 10 | `Coming` | the line of 1 or 2, else the direction for a bed and "in the Nether" for an anchor |

The sentence at the foot, in the same order:

1. "You lie asleep in the Cherry Grove, 340 blocks east of where you began."
2. "Your bed, in the Cherry Grove, 340 blocks east of where you began."
3. "A bed in the Taiga, 1240 blocks north-east of where you began. You last lay here last night."
4. "A bed 41 blocks under the Forest, 80 blocks west of where you began."
5. "An anchor in the Crimson Forest, in the Nether, with 2 charges left."
6. "An anchor in the Crimson Forest. It is empty, but you can wake here."
7. "Here you first opened your eyes in this world."
8. "The bed is gone. You cannot wake here."
9. "Nobody can say what is left here. You may try."
10. "The land is still coming out of the clouds. You can wake here all the same."

Sentences 5 and 6 begin with "Your anchor," in the place of "An anchor" when it is his respawn point. Eight directions
from `world.spawn`; under 24 blocks "beside where you began". Nights by `Clock::day`: "today", "last night", "3 nights
ago". When two cards have the same name and the same line, the later one says the night in its line: "last here 3 nights
ago". If that says the same as well, or nobody knows the night, the direction stands there for a bed, and at last the
cell ("at 200, 64, -90", "Nether 8, 100, 8"). A sentence that is too wide loses first the night, then " of where you
began", then it ends in dots; so do names.

**A world from before this version** (`Homes::older`), in the first five dreams: "Beds you slept in long ago hang here
once you touch them again." His old file knows one point, and the book promises all beds. The line does not hang on an
entry without a day: the click on the bed that brings him here gives that entry its day.

### 11.3 Keys, mouse, motion

| he does | it happens | sound |
|---|---|---|
| the pointer over an island | it lifts by 3, the sentence speaks of it | |
| click on an island | it is picked: lifts by 5, light behind it, glides into view | `Chime`, if another |
| click on the picked one, Enter, Space, "Wake here" | white in 0.5 s, then `wake_at` | `LightReturns` |
| the same on one that is gone, or with nothing picked | nothing but the sentence | |
| wheel | to the beginning of the next row, gliding, stops at both ends | |
| arrow keys; Page Up, Page Down, Home, End | pick beside, above, below; a page, first, last | `Chime` |
| Escape, the inventory key, "Dream on" | `dream_on`: he stands in the water | `BathSplash` |
| click on the sky | nothing | |

A pointer that lies still since a key picked, or since the screen opened with a place picked, points at nothing.

**What is picked at first**: in the first dream nothing, and "Wake here" is pale, so that a click on an island to look
at it does not end the dream; the first arrow key picks the first. From the second dream on the island of
`first_home()`. Only Escape counts in the first 0.6 s after the screen has opened in the first dream, 0.3 s later.

Everything that moves is a function of `ScreenLayout::seconds`: the white `(1 - t / 1.2)^2`; island i of those in view
from `0.25 + 0.07 * min(i, 11)` s on, in 0.6 s, from clear to full and from 10 units lower, slowing down; a glide
0.28 s.

**The white lies over everything.** The last primitive of the frame is `UiPrim::Fill` over the whole canvas in FFFFFF
with the alpha of the moment, on opening and, rising to full in 0.5 s, on leaving (`game/ui_prim.rs:30`). It is left out
once its alpha is 0. After 1.7 s two frames are equal, so nothing is painted (R586). While it moves a frame takes 5 to 7
ms of painting (estimate).

## 12. Contracts

A type or a function belongs to the unit named. Who needs one of another unit writes it into his copy exactly as it
stands here, in the file named here, with a body that is just enough for his tests (**a stand-in**), and lists it in
his report. At the join the owner's file is taken whole and the stand-in goes. **Each file with a stand-in has one owner
and nobody else's work in it.** Nobody changes a signature of this section.

**The common ground.** The fourth member of `DimensionId` is needed by all five units, and the compiler then asks for an
arm in twelve places, `ready_plans` in `chunk_loader.rs` (R611) among them. Each unit writes these lines word for word,
so that the copies agree at the join. Unit 1 alone does the rest of section 6.

```rust
// core/src/dimension_id.rs, after End in the enum
  /// The dream over the clouds, small and our own (docs/aether_design.md, 6; APPROX, R616).
  Aether,
// ALL becomes [DimensionId; 4] with DimensionId::Aether last. After the arm of the End in the five matches:
      DimensionId::Aether => DimensionType::AETHER,
      DimensionId::Aether => "the_aether",
      DimensionId::Aether => "The Æther",
      DimensionId::Aether => DimensionId::Overworld,
      DimensionId::Aether => 3,
// core/src/dimension_type.rs, the last field, false in OVERWORLD, NETHER, END and in the two literals of the tests
  /// Whether it is the dream: nothing hurts there, the clock stands still, and it has a sky of its own (R616).
  pub dream: bool,
// and pub const AETHER with the values of 6.1
// game/src/session/link.rs:84, provisions.rs:61 and :141, stronghold_cmd.rs:50, stronghold_watch.rs:164
      DimensionId::End | DimensionId::Aether => /* what stands there for the End */
// game/src/session/travel.rs:263
      DimensionId::End | DimensionId::Aether => {
        panic!("{to:?} has no portal search (Spec 1.3.6, R390)")
      }
```

A stand-in of `AetherPlan` for units 2 and 3 is a floor of calcite in layer 212 from (-16, -12) to (24, 24) with the
bed, the two chests, the water of the bath and of the pool in the cells of 3.3 and 3.2, and the wards of 3.4.

```rust
// ---- unit 1 ----
// core/src/dimension_id.rs: Aether, after End, code 3. core/src/dimension_type.rs: pub dream: bool, pub const AETHER.
// world/src/ship_stock.rs: AetherBook, last. items/src/book_id.rs: TheAether = 3, "the_aether", no item.

// gen/src/aether_plan.rs
/// The island of the dream, its house, its pier and its islets. The same in every world.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AetherPlan;
impl AetherPlan {
  /// The top layer of the lawn.
  pub const LAWN: i32 = 212;
  /// Who sinks under this height is in the white.
  pub const FADES_UNDER: f64 = 204.0;
  /// Who sinks under this height falls out of the dream.
  pub const FALLS_UNDER: f64 = 193.0;
  pub(crate) fn write(&self, chunk: &mut Chunk, c: &Content);
  pub(crate) fn record_stocks(&self, region: &mut ChunkRegion);
  pub fn cells_in(&self, chunk: ChunkPos, c: &Content) -> Vec<(BlockPos, BlockStateId, Option<ShipStock>)>;
  pub fn chunks(&self) -> ChunkRect;             // (-7, -5) to (4, 13)
  pub fn wards(&self) -> [CellBox; 5];
  pub fn house(&self) -> CellBox;
  pub fn bath(&self) -> CellBox;
  pub fn pool(&self) -> CellBox;                 // the water that counts, without the rim that runs over
  pub fn bed(&self) -> BlockPos;                 // the head
  pub fn bedside(&self) -> BlockPos;
  pub fn fire(&self) -> BlockPos;
  pub fn food_chest(&self) -> BlockPos;
  pub fn gear_chest(&self) -> BlockPos;
  pub fn doorstep(&self) -> BlockPos;
  pub fn bell(&self) -> BlockPos;
  pub fn flowers(&self) -> [(BlockPos, SmallFlower); 32];
}

// game/src/wake_at.rs
/// A place where he can wake: a bed or an anchor by its dimension and cell, or the spawn of the world.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum WakeAt { Home(DimensionId, BlockPos), WorldSpawn }

// save/src/dream_way.rs
/// How a dream began. The numbers are written to disk.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DreamWay { Bed = 1, Ship = 2, Command = 3 }

// game/src/dream_trip.rs
/// A trip that begins in the next tick.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum DreamTrip { Into(DreamWay), Home(WakeAt) }

// game/src/dream_op.rs, parsed in game/src/command.rs as Command::Dream(DreamOp)
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DreamOp { Enter, Wake, Rebuild, Status }

// game/src/arrival.rs: Landing::Dream, with its arm in finish_arrival: self.land_in_dream()
// game/src/session/travel.rs: set_out becomes pub(super)

// game/src/session/aether.rs, with the fields dream_trip: Option<DreamTrip> and aether: AetherWatch in Session
/// Ticks to the horn and to the hint, the rest of the bell, the last line of the doorstep.
#[derive(Debug, Default)]
pub(super) struct AetherWatch { /* private */ }
impl Session {
  pub(super) fn guard_aether(&mut self);                       // the wards; in the dream only
  pub(super) fn tick_aether(&mut self);                        // beside tick_harbour: fire, horn, hint, lost things,
                                                               // and catch_faller before the lost things
  pub(super) fn dream_begins(&mut self, first: bool);          // at W: horn in 60 ticks; first: the hint in 600
  pub(super) fn bell_in_aether(&mut self);                     // called at WorldEvent::BellRung
  pub(super) fn aether_wind(&self) -> f32;                     // a third to choose from in play_wind
  pub(super) fn plant_dream_flower(&mut self, nth: u32);       // from 1 on; nothing over 32
  pub(super) fn rebuild_aether(&mut self) -> Result<CommandOutput, CommandError>;
  pub(super) fn set_on_doorstep(&mut self);                    // sets the player there, at rest
  pub fn drawn_distance(&self) -> u32;
}
impl Game { pub fn drawn_distance(&self) -> u32 }              // the setting without a session
// game/src/session/harbour.rs: is_bathing, tend_fire and the chest by the dimension; the chest from
//   fn food_at(&self) -> BlockPos

// ---- unit 2 ----
// render/src/renderer.rs
pub fn draw_dream_sky(&mut self, seconds: f32);
// second writer: gen/src/great_ship.rs: pub fn dreamt() -> GreatShip
// game/src/session/far_ship.rs, with the field far_ship: FarShip in Session
pub(super) fn tick_far_ship(&mut self);                        // one line after tick_aether
pub(super) fn call_far_ship(&mut self);                        // one line in bell_in_aether
pub(super) fn far_ship_sight(&self) -> Option<ShipSight>;
pub(super) fn far_ship_chunks(&self) -> Option<ChunkRect>;

// ---- unit 3, first writer ----
// player/src/home.rs
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Home { pub point: RespawnPoint, pub day: Option<u64> }   // None: from an older file
// player/src/homes.rs
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Homes { list: Vec<Home>, pub older: bool }          // the one used last at the end
impl Homes {
  pub const MOST: usize = 64;
  pub fn note(&mut self, home: Home);                          // in the place of one with the same dimension and cell
  pub fn forget(&mut self, dimension: DimensionId, pos: BlockPos) -> bool;
  pub fn at(&self, dimension: DimensionId, pos: BlockPos) -> Option<&Home>;
  pub fn latest_first(&self) -> impl Iterator<Item = &Home>;
}
// player/src/player.rs: pub homes: Homes, pub dreaming: bool, pub sheltered: bool (all empty or false in a new player)
pub fn settle(&mut self, point: RespawnPoint, w: &World);
pub fn has_dream_tail(&self) -> bool;                          // whether its record says something new (9.1)
pub fn waking_spot(w: &World, point: RespawnPoint) -> Option<Vec3>;         // free function
// save/src/dream_record.rs
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DreamRecord { pub dreams: u32, pub now: Option<DreamWay>, pub wings: u8 }
// game/src/wake_point.rs
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WakePoint {
  pub at: WakeAt,
  pub dimension: DimensionId,
  pub pos: BlockPos,
  pub kind: Option<RespawnKind>,                               // None: the spawn of the world
  pub day: Option<u64>,
  pub yours: bool,                                             // it is Player::respawn
  pub asleep_here: bool,                                       // and he fell asleep in it
}
// game/src/session/homes.rs
pub(super) fn every_point(&self) -> Vec<WakePoint>;            // never empty
pub fn wake_points(&self) -> Vec<WakePoint>;                   // without the near doubles; never empty
pub(crate) fn first_home(&self) -> WakeAt;
pub(super) fn tick_homes(&mut self);
pub(super) fn knows_the_dream(&self) -> bool;
pub(crate) fn is_first_dream(&self) -> bool;                   // dreams <= 1
// game/src/session/saving.rs: fn unload_chunk(&mut self, pos: ChunkPos) -> Option<ChunkCapture>

// ---- unit 3, second writer ----
// game/src/arrival.rs: Landing::Wake(WakeAt, bool), the flag: the dream began aboard a ship. House goes.
// game/src/session/dreaming.rs, all of it; unit 1 has a stand-in of this file
pub(super) fn tick_dream_trip(&mut self) -> Result<(), GameError>;          // right after tick_bath
pub(super) fn land_in_dream(&mut self);
pub(super) fn land_awake(&mut self, at: WakeAt, by_ship: bool) -> Result<(), GameError>;
pub(super) fn catch_faller(&mut self);
pub(super) fn bed_in_dream(&mut self);                         // for a bed that is used in the dream, from sleep_in
pub(crate) fn dream_command(&mut self, op: DreamOp) -> Result<CommandOutput, CommandError>;
pub fn wake_at(&mut self, at: WakeAt);                         // from full white; the trip begins in the next tick
pub(crate) fn trip_colour(&self) -> Option<Rgb>;               // while the picture is covered for a trip
// game/src/session/sleep.rs: tick_sleep(&mut self, input: &PlayerInput)
// game/src/screen.rs: Screen::Loading gets over: Option<Rgb>. With a colour ScreenLayout::loading fills the canvas with
// it and shows no words, only a line 1 unit high at the lower edge as long as the progress, a little darker.
// render/src/renderer.rs: pub fn near_built(&self, reach: u32) -> bool; game/src/game.rs: pub fn set_near_built(&mut
// self, built: bool), called in App::sync_world_gate beside set_terrain_built

// ---- unit 4 ----
// world/src/land_top.rs
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LandTop {
  pub top: BlockStateId, pub ground: BlockStateId, pub y: i16, pub depth: u8, pub biome: Biome, pub rock: bool,
}
impl LandTop { pub fn of(chunk: &Chunk, lx: u8, lz: u8, eye: Option<i32>, c: &Content) -> Option<LandTop> }
// world/src/land_map.rs
#[derive(Clone, Debug, PartialEq)]
pub struct LandMap { /* centre, eye, tops, mark */ }
impl LandMap {
  pub const REACH: i32 = 64;
  pub fn new(centre: BlockPos, roofed: bool) -> LandMap;
  pub fn chunks(centre: BlockPos) -> Vec<ChunkPos>;
  pub fn take(&mut self, chunk: &Chunk, c: &Content);
  pub fn top(&self, dx: i32, dz: i32) -> Option<LandTop>;
  pub fn centre(&self) -> BlockPos;
  pub fn mark(&self) -> Option<BlockStateId>;                  // None: its own chunk was not read
  pub fn biome(&self) -> Option<Biome>;
  pub fn depth_of_point(&self) -> i32;
}
// save/src/land_reader.rs
impl LandReader {
  pub fn new(world: &Path, c: &'static Content) -> LandReader;
  pub fn chunk(&mut self, dimension: DimensionId, pos: ChunkPos) -> Result<Option<Chunk>, SaveError>;
}
// game/src/point_state.rs
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PointState { Coming, Stands, Gone, Unread }
// game/src/land_maps.rs
impl LandMaps {
  pub(crate) fn start(world: PathBuf, points: Vec<(WakeAt, DimensionId, BlockPos)>, c: &'static Content) -> LandMaps;
  pub(crate) fn poll(&mut self);                               // never waits
  pub(crate) fn of(&self, at: WakeAt) -> Option<&LandMap>;
}                                                              // Drop ends and joins the thread
// game/src/session/lands.rs, all of it, with the field lands: Option<LandMaps> in Session; unit 3 has a stand-in
pub(super) fn read_lands(&mut self);                           // in poll_lands once B1 is written; in create
pub(super) fn forget_lands(&mut self);                         // at the beginning of switch_dimension
pub(super) fn poll_lands(&mut self);                           // once a tick
pub fn land_map(&self, at: WakeAt) -> Option<&LandMap>;
pub fn point_state(&self, point: &WakePoint) -> PointState;    // stand-in: Coming
// render/src/renderer.rs
pub fn island(&mut self, map: Option<&LandMap>, light: u32) -> PackImage;

// ---- unit 5 ----
// game/src/session/choosing.rs, all of it, with the field choosing: bool in Session; unit 3 has a stand-in whose
// begin_choosing calls wake_at(first_home())
pub(super) fn begin_choosing(&mut self);                       // from tick_bath, in the full white
pub(super) fn stop_choosing(&mut self);                        // from wake_at and switch_dimension
pub fn is_choosing(&self) -> bool;                             // not without water, nor while an arrival waits
pub fn dream_on(&mut self);                                    // stop_choosing, and the bath rests (rest_bath, unit 3)
pub(crate) fn wake_cards(&self) -> Vec<WakeCard>;
pub(crate) fn hear_choice(&mut self, sound: Sound);
// game/src/session/harbour.rs, unit 3: pub(super) fn rest_bath(&mut self): it counts again after he has left the
// water, or after 100 ticks more in it
// game/src/wake_card.rs
#[derive(Clone, Debug, PartialEq)]
pub struct WakeCard {
  pub at: WakeAt, pub name: String, pub line: String, pub told: String, pub light: u32, pub open: bool,
}
impl WakeCard {
  pub(crate) fn of(
    p: &WakePoint, map: Option<&LandMap>, state: PointState, spawn: BlockPos, today: u64, c: &Content,
  ) -> WakeCard;
}
// game/src/wake_view.rs, held by Screen::Wake(WakeView)
//   WakeView { picked: Option<WakeAt>, offset, from, moved, opened, deaf, leaves: Option<(WakeAt, f32)> }
// game/src/wake_field.rs
//   WakeField::of(canvas, count), card(index, offset) -> UiRect, offset_showing(index, offset) -> i32
// game/src/ui_prim.rs
Island { rect: UiRect, card: UiRect, at: WakeAt, light: u32, name: String, line: String, words: u32, alpha: f32,
         picked: bool, open: bool, shown: (i32, i32) },        // rect: the picture; words: the scale of the text
SoftButton { rect: UiRect, label: String, hovered: bool, enabled: bool },
// game/src/wake_input.rs, impl Game: sync_wake, wake_key, wake_click, wake_scroll
pub fn dream_sky(&self) -> Option<f32>;                        // seconds, while the screen is on top
```

**Shared files, and who writes what in them.** A stand-in file is marked with s, its owner with "all".

| file | 1 | 2 | 3 | 4 | 5 |
|---|---|---|---|---|---|
| `session/dreaming.rs` | s | | all | | |
| `session/lands.rs`, `point_state.rs` | | | s | all | |
| `session/choosing.rs` | | | s | | all |
| `game/session.rs`, `session/travel.rs` | below | below | below | below | below |
| `session/harbour.rs` | bath, pool, fire, chest | | times and end of `tick_bath`, `rest_bath`, food | | |
| `session/ship_view.rs` | | `ship_sights` | `veil`: colour, white of a fall | | |
| `session/ship_cmd.rs`, `ship_scene.rs` | | | `visit_house`; `open_cabin` | | |
| `session/voyage.rs` | | `kept_rects` | | | |
| `session/books.rs`, `fixed_stock.rs`, `command.rs`, `player/interaction.rs` | all | | | | |
| `game/arrival.rs` | `Dream` | | `Wake`, `House` goes | | |
| `game.rs`, `screen.rs`, `screen_layout.rs` | `drawn_distance` | | `over`, `near_built`, `leave_out` | | `Wake` |
| `player/player.rs` | harm, air, food in the dream | | `settle`, `waking_spot`, `sheltered`, fields | | |
| `gen/generator.rs` | the arms | docks in the arm of `decorate` | | | |
| `render/renderer.rs` | | sky, light, clouds, `draw_dream_sky` | `near_built` | `island`, one field | |
| `app/app.rs`, `headless.rs` | `render_settings`, `shot_settings` | | one line in `sync_world_gate` | | `draw` |
| the lines of 5.3 | as marked | | as marked | | |

`game/session.rs`:

- 1: the fields `dream_trip` and `aether`; the lines `tick_aether` after `tick_harbour` and `tick_dream_trip()?` after
  `tick_bath()?`; in `sleep_in`, first of all, `bed_in_dream` in the dream; `play_wind`; `BellRung`; `spawnable_chunks`
  and `finish_ready`; `load_radius` and `simulation_distance`.
- 2: the field `far_ship` and the line `tick_far_ship`.
- 3: `create` (9.2); `night_skip`; `tick_sleep(input)`; the line `tick_homes`; the field `kept` with `adopt`,
  `capture_unload` and `unload_far`.
- 4: the field `lands`, `read_lands` at the end of `create`, the line `poll_lands`. 5: the field `choosing`.

`session/travel.rs`:

- 1: `portal_destination`, `portal_candidates`, the arm of `Landing::Dream`, `guard_aether` in `switch_dimension`,
  `set_out` for all.
- 2: the line that begins `far_ship` anew in `switch_dimension`.
- 3: in `switch_dimension` `finish_saving` and `stop_choosing` at the beginning, which landing is dropped, the capture
  by `unload_chunk`, `dreaming` and `now`; the arm of `Landing::Wake`; `Landing::House` goes.
- 4: `forget_lands` and `read_lands` in `switch_dimension`.

## 13. The units

Five, written at the same time in separate copies of the same tree, joined in this order: 1, 2, 3, 4, 5. Each has its
own row in docs/architecture.md, R616 to R620, and its tests begin with that number. After each join the lead builds,
runs all tests and plays. Where a unit has two writers, the second begins with the files of the first.

**1. THE PLACE, R616** (some 1,000 lines of code, 650 of tests). Sections 3 without 3.6, 5.1, 5.2, 6, the parsing of
`dream`. *First writer*: `core`, `world` (three functions, `ShipStock`), `gen` (`aether_plan.rs`, `house_plan.rs`,
`generator.rs`), `items` (`book_id.rs`), `mobs` (`item_entity.rs`), `player` (rules of 6.2, `WARDED_BED_TEXT`),
`render/books` and `book_texts.rs`, `save/dream_way.rs`. *Second writer*: `game` and `app` as in the table.
His stand-in of `session/dreaming.rs`: `tick_dream_trip` makes a waiting trip at once, `Into` with `set_out` and
`Landing::Dream`, `Home` with `leave_end` (`travel.rs:223`); `land_in_dream` sets him at the bedside, facing west, and
calls `dream_begins(true)`; `catch_faller` calls `set_on_doorstep`; `bed_in_dream` says its line; the bath and `dream
wake` write `dream_trip = Some(Home(WorldSpawn))`.
*To see: the whole place, by the command `dream`, still under a common sky.*
Tests: the Aether is listed once with code 3; no two dimensions have the same rules; the clock stands and the game time
goes on; no rain without weather; the plan is whole in any order of chunks, each container has its stock once and
`stand_of` knows all five lecterns; every place of the walk (gear, stands, food, bath, door, pool, tree, bell, both
islets) is reached without a jump and left again, but for the step out of the water; three free rows at head, landing
and foot of the stairs, x -1 to 1 free from the door to the stairs; the stands are seen from the pillow and the water
from the bedside; the pool is still after 200 ticks; no block of the Overworld beyond the plan; nothing but the kill
command hurts (over `DamageType::ALL`); 20 minutes of running cost no food; no bed and no anchor explodes; a portal
block does nothing; an item, a full chest boat ridden and not ridden, and a block of sand that fall off come back; the
loading screen goes away at a render distance of 32 and of 2, with the simulation distance at 32 and few chunks loaded;
the harbour's house keeps its hash.

**2. THE LOOK, R617** (250 and 150; the ship 150 and 90). *First writer*: section 4. Files: `render/dream_look.rs`,
`sky_input.rs`, `sky_renderer.rs`, `gpu_sky_uniform.rs`, `cloud_sky.rs`, `cloud_rays.rs`, `gpu_world.rs`,
`renderer.rs`, `bitmap_font.rs`; `app/frame_bench.rs`, `frame_bench_options.rs`, `cli.rs`: `--bench-aether`, which runs
`dream`, sets him on the end of the pier and times frames (after the trip it hands the renderer `shot_settings` anew).
Assumes: the field `dream`, `AETHER`, and the command `dream`. *Second writer*: 3.6, with `SAILS` true. Files:
`gen/great_ship.rs`, `gen/generator.rs`, `game/session/far_ship.rs`, `ship_view.rs`, `voyage.rs`, and the lines named in
the table. The lead sets `SAILS` when the frame times are known.
*To see: the evening, the sea of clouds, the letters, the ship.*
Tests: the look does not change with clock and rain; the sea has no hole over five seeds; no cloud reaches layer 213;
both ways of drawing give the same dream; Overworld, Nether and End look as before; the two letters are drawn also
with a font of a pack; the ship lies within the layers 0 to 255, her bow is at x -60 in the first tick, a ring in the
pause brings her within 200 ticks and one while she is there changes nothing; with `SAILS` false no chunk is kept.

**3. THE SLEEPER, R618** (1,150 and 850). Sections 7, 8, 9. *First writer, what is remembered*: section 7, "Land that
did not change" in 8.5, 9.1, 9.2 without the landing. Files: `player/home.rs`, `homes.rs`, `player.rs`,
`player_codec.rs`; `save/dream_record.rs`, `level_data.rs`, `world_save.rs`; `game/wake_point.rs`, `session/homes.rs`,
`saving.rs`, `session.rs`, `travel.rs`; and `dream: DreamRecord::default()` in every literal of `LevelData` (in
`save/src/level_data.rs`, `world_save.rs`, `save/tests/spec_checks.rs`, and in `game/src` `game.rs`, `session.rs` and
`session/` `boat_chest.rs`, `menu_tests.rs`, `pedestals.rs`, `provisions.rs`, `readout.rs`, `reward_tests.rs`,
`stronghold_fixture.rs`, `stronghold.rs`). *Second writer, the sleep*: the rest of 8 and 9, 5.3. Files:
`session/dreaming.rs`, `sleep.rs`, `harbour.rs`, `drowsiness.rs`, `arrival.rs`, `travel.rs`, `ship_scene.rs`,
`ship_cmd.rs`, `ship_view.rs`, `game.rs`, `screen.rs`, `screen_layout.rs`, `render/terrain_grid.rs`, `renderer.rs`,
`app/app.rs`. Assumes: `AetherPlan`, `aether.rs` of unit 1, `lands.rs`, `choosing.rs`.
*To see: a night that leads into the dream and home again; the end of a voyage.*
Tests of the first: an old player file without a point and an old level keep their bytes; an old file with a point
reads as one home without a day, keeps its bytes until he uses a bed, and is `older` after that too; the first tail is
in `player.dat_old` as well; every mixture reads back; a 65th home takes the place of the oldest; two beds in one house
are one point and the other one shows when the first is gone; a walled-in bed still has a waking spot; an anchor with
blocked sides beside lava sets nobody into it; an empty anchor keeps its charges; land that did not change is not
written at a trip, and land with a creature that has left, a chest, a tick or a refused save is.
Tests of the second: before the first dream a bed skips the night, but not in a level with the house at the harbour; a
sleep in a known dream wakes in the house and the bath leads home in the morning; the staging of 8.6; **a world left at
each tick from the click to the house, and from the bath to the bed, opens whole**; each mixture of old and new files
opens (9.3), and the dream reopened out of the black keeps his place and counts once; neither landing waits for ever
behind the loading screen; a voyage ends in the dream with one pair of wings and an open cabin, with a full bag in the
chest of gear, and after a crash behind each file of step 4 never without them; `dream` from the Overworld, from the End
on foot, and aboard a waking, a sailing and a docked ship; who falls wakes where he slept, in the first dream on the
doorstep; a day in the dream takes no time; a picked bed that is gone leads to the one that was his, which stays his,
and only without any to the spawn; two beds in one stronghold give no kit in ten nights; a zombie beside the bed takes
no health before his eyes are open, and does so when he strikes first; a kill in the dream ends it; a disk that refuses
ends neither the game nor the dream, on both ways, and he wakes once it writes again; the commands of 9.5 where they do
nothing; no line about lag after a slow trip. The 9 tests of `sleep.rs` that end at the harbour are rewritten; two in
`harbour.rs` begin with a teleport instead of `ship house`.

**4. THE MAPS, R619** (680 and 520). Section 10. *First writer*: `world/land_top.rs`, `land_map.rs`;
`save/land_reader.rs`; `game/land_maps.rs`, `point_state.rs`, `session/lands.rs`. *Second writer*:
`render/biome_tint.rs`, `map_colours.rs`, `island.rs`, `mesh_builder.rs`, `renderer.rs`, and the PNG test.
Assumes: `WakeAt`, `WakePoint`, `every_point`.
*To see: an ignored test in `app` that takes a world folder and a place from two environment variables and writes the
island over the colour of the sky as a PNG, four pixels to a texel, and beside it the same land flat from above. The
colours are tuned with it on the owner's land, on a bed inside a house, and he sees both pictures when he decides.*
Tests: the three rules from above and the cut in the Nether, also at layer 126 and on the roof; the same map in any
order of chunks, 62 to 69 of them for each place in a chunk; the reader changes no file; each `PointState`, with a
damaged and with a missing region; the thread is over within a second when dropped among 40 points; no hole between top
and foot; the last row of the picture has an alpha under 16 for a south rim at every lift from -6 to 12; the house over
the point keeps its colours; without land all is cloud; the tint is that of the world; the light of a deep bed hangs in
the earth.

**5. THE SCREEN, R620** (800 and 600). Section 11. *First writer*: `game/wake_card.rs`, `wake_view.rs`, `wake_field.rs`,
`wake_input.rs`, `screen_layout/wake.rs`, `session/choosing.rs`, `ui_prim.rs`, `ui_frame.rs`, `game.rs`, `screen.rs`,
`screen_layout.rs`. *Second writer*: `render/island_look.rs`, `gui_painter/island_art.rs` (texels as squares through
`Overlay::blend`, never smoothed; behind the picked island a white glow; a soft button is white at 0.45, or 0.70 under
the pointer, without its corners); `app/island_pictures.rs`, `ui_bridge.rs`, `app.rs`. `world_in_view` counts the screen
as covering, so that no picture of a world is taken of it.
Assumes: `wake_points`, `first_home`, `is_first_dream`, `wake_at`, `land_map`, `point_state`, `Renderer::island`,
`draw_dream_sky`.
*To see: the whole thing.*
Tests: every rectangle of 11.1, no island outside for 1 to 60 points on five canvases; in the first dream nothing is
picked and the first click wakes nobody; the first click picks and the second wakes, also with a wait between them;
nothing counts in the first 0.6 or 0.3 s but Escape; one that is gone wakes nobody; a click beside the picked island on
small cards picks the neighbour; scrolling stops at both ends; the white covers heading, words and islands on opening
and on leaving; the frames at 1.8 s and at 60 s are equal; two cards never say the same; all words fit 320 by 240 and
are ASCII; closing the screen does not open it again at once, and standing on in the water does after 100 ticks.

## 14. Cost and risks

1. **Every night costs two trips** (measured since: point 12). Written as today, the land of 32 chunks takes some 1.6 s
   (worked out). With 8.5 only
   chunks with something in them are written: by the same figures 0.2 to 0.5 s, if one in eight has. Then 1 to 2 s to
   load the dream; home 0.3 s and some 1.5 s until the 12 chunks round him are drawn. **The lead measures
   both ways with the lag log as soon as unit 3 is joined**, once with `unload_chunk` always giving the capture. Help,
   in this order: a smaller first ring than 12; later, to keep the land in memory while he dreams, a large change to
   saving that is not proposed now.
2. **Land that is not written** is the one new way to lose something. The rule (8.5) leaves out only a chunk that lay
   bare in the files, is bare now, and has neither the mark nor the number of a change, and never while a save is under
   way. Its tests take each of these away in turn.
3. **60 frames a second**: the sea of clouds is the only new load, and there is hardly any land beside it. Not
   measured, here or in R587. `--bench-aether` before anything is built on it. First to go: the upper layer, then the
   ship.
4. **Ticks under 25 ms**: in the dream there is no land to make after the first second and no creature. `tick_homes`
   reads at most 64 blocks a second, the map thread works beside the terrain workers. The tick of a trip was long and
   black until R704 and R720.
5. **Two that wait for each other** (6.2, 8.1): both would hang the game behind a dark picture. Each has its test.
6. **Silent places** (6.3): the list is for the review.
7. **A changed island** does not reach chunks that are saved: `dream rebuild`, which overwrites the lawn too.
8. **Pale on pale**: clouds, wool and horizon are close in tone. If it looks flat, raise the glow of the clouds from
   0.40 to 0.55 first. Nobody has seen the colours of the maps either; the PNG of unit 4 comes early.
9. **A map is slanted**: at best three columns in four are seen. Half of a map of the Nether can be rock.
10. **A disk that fills between step 2 and step 5 of a trip** ended the game until R704, and at a portal too. Now the
    trip goes on, and the land waits in memory with its level and its player (8.5).
11. **The wings** are there twice if the game crashes between the two files of step 4 and the land of B1. They are never
    gone.
12. **What the owner's logs say** (28 December, 1,764 chunks): the tick of a trip took 1.4 to 2.8 s, half of it S1 and
    half of it S3 or what is B1 now. Each of the two writes every region file that it touches anew, so a save of 17
    changed chunks takes nearly as long as one of all. That is the time of the save thread now, and he waits for the
    first of the two only. The next log says what the tick takes: `Travel` and its four parts in a `SLOW_TICK`, or no
    such line.

## 15. What the owner decides

| question | built if he says nothing |
|---|---|
| Do beds lead to the dream now, in his present world? | yes, from the next sleep on: he has been at the harbour |
| His old beds: the file knows only the last one. | the others come back when he touches them; the screen says so |
| His world cannot go back to an older build once a bed was used. | so it is; a copy is made before he plays |
| Does a dream take no time, so that who wakes by night wakes in the morning? | yes |
| Does he wake at once when he turns over in the bed, from the second dream on? | yes |
| Does the food chest fill itself each time? | full after a voyage, one breakfast after a sleep |
| The first dream cannot be left by a fall or by the bed. | so it is; the bath and the pool lead out |
| Several beds in one house: one island or each its own? | one, the bed used last |
| Maps as islands at a slant, or flat from above? | islands; he sees both of his own land first |
| Waking at an anchor: does it cost a charge, and does an empty one work? | no charge, and it works |
| Land that he has never seen: cloud, or worked out from the seed? | cloud |
| An evening that stands still, clouds below and above? | yes, the upper clouds as far as the frames allow |
| A ship that passes far out, comes when the bell is rung, and cannot be reached? | yes, if the frames allow it |
| The house at the harbour in the End? | it stays; the cabin of the ship that brought him is left open |
| May he build on the lawn? | yes; house, pool, stairs, pier and the walk in the north are guarded |

## 16. What the critics said and was done otherwise

Three critics had 37 findings. Each was checked against the code; none was wrong in its fault. 24 are done as proposed.
In the other 13 the fault is mended in another way:

1. **An extra `save_player` before S1; take the wings at tick 200.** The wings still change hands at the trip. If he
   left the ship between 200 and 260 with a full bag, they would be owed to him with no dream to bring them. Instead
   hands, save, wings, level and player go in one tick (8.5), so nothing lies between. Since R704 some ticks lie between
   the save and the wings, and he is held in them, so nobody leaves the ship with them.
2. **The order of `finish_saving`, `dock_ship` and wings.** `finish_saving` alone gives no answer when no save is under
   way, so one is begun first. The level is written with `now` in the same step, which closes the gap with the docked
   ship.
3. **The gate against a full disk: begin a save when the screen opens or the fall begins.** One gate in
   `begin_dream_trip` begins and finishes a save itself, for both ways and the command. In the dream there is little to
   write, so the wait is short. Since R704 the gate is `tick_dream_trip`, and it waits from tick to tick.
4. **Write no land that did not change, by its number.** The number alone is not enough: `set_raw` and `set_biome` set
   only the mark `dirty`. The rule asks for both, only for chunks that hold nothing but blocks, and not while a save is
   under way, or a refused save would lose what is no longer loaded.
5. **Dock her by the voyage alone, whether he is aboard or not.** He is asked whether he is aboard, but cannot leave any
   more: `dream_trip` holds him. By the voyage alone, `dream` typed on foot would dock a ship that sails off without
   him, and give him the wings out of her loom.
6. **The short way by a click or Sneak.** Sneak gets a sleeper up everywhere else in the game, so it does here. The use
   button sleeps on. He lies until he moves, at most 100 ticks, or the 10 held ticks would leave no time to choose.
7. **Merge near beds in `Homes::note`.** They are merged where the list is shown. In `note` a bed would be forgotten
   although it stands, and nobody would find it when its neighbour burns.
8. **The picked island, or the one under the pointer, at double size.** Only the picked one, at the middle size. One
   that grows under the pointer would cover its neighbours while he aims at them.
9. **Tell him of old beds while an entry has no day.** The click on the bed that brings him to the dream gives his one
   old entry its day, so the line would never be seen. It has a flag of its own, for five dreams.
10. **The bell calls the ship, and a silhouette or lamps if she is left out.** The bell and the shorter pause are done.
    No silhouette: two lamps of the road are in view from the pier already.
11. **Flatten the maps, and a flat view for the picked island.** Flattened. No second view on the screen: the owner sees
    both pictures of his own land first and decides on one.
12. **The picture 156 rows high, or shorter earth.** Shorter earth: with the flatter view it is 9 rows at most, and no
    card changes its size.
13. **The bath begins again after 100 ticks, or a line tells him to step out.** The first of the two.

Two findings were widened: `near_built` also waits for the ship in the window, and a refused disk on the way home sets
one who fell on the doorstep and not back into the fall.
