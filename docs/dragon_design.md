# The dragon, her towers and the harbour: the whole design

This file is binding for the writers. `world.md`, `dragon.md`, `places.md` and `senses.md` beside it hold reasons,
trials and drawings; where they differ from this file, this file wins. The words of the owner (REQUEST.md, 27 December
2026) are the specification. "APPROX" marks a choice of our own, and every figure, name and text here is one unless a
source is named. Paths are below `crates/`; `game/`, `gen/` and so on mean `game/src/`, `gen/src/`. Line numbers are
those of the fixed copy: look for the name.

**The base** is the tree in which the Æther (R616 to R620, docs/aether_design.md) and the gravity of the End (R626)
are joined. Nothing here was compiled. "Worked out" means found by a program that was run; "estimate" means neither
that nor measured. The two programs of sections 19 and 20 are part of the design.

| | | | |
|---|---|---|---|
| 1 | the choice, what was settled, what was found | 11 | saves, death, commands, his world |
| 2 | the story, step by step | 12 | all numbers |
| 3 | every point of the owner, answered | 13 | what it costs |
| 4 | the place: heights, layers, ways in and out | 14 | contracts |
| 5 | the island and the towers | 15 | the units |
| 6 | the dragon | 16 | the order of joining |
| 7 | the crystal and the fall of a tower | 17 | risks |
| 8 | the two ends, the wreck, the fall | 18 | what the owner decides |
| 9 | the harbour, its ship, the Æther | 19 | the program of the places |
| 10 | bars, music, sounds, light, the score | 20 | the program of her body and her flight |
| | | 21 | what the critics said and was done otherwise |

---

## 1. The choice

1. **True heights in one world.** The End gets 320 layers, 0 to 319. The stage hangs exactly over THE HARBOUR that
   exists: its ground at layer 199, its crystals up to 319, the quays at 72. When the island is gone he falls, and
   what lies under him is the harbour. Nothing is carried over, nothing loads in the fall, there is no seam.
2. **One record owns the story and every clock of it**: `DragonRecord` in `haiku_core`, saved in the level. Towers,
   stones, dragon, bars and score read it. What runs is what is saved. Nothing of her body is saved.
3. **The stones follow the record.** A chunk is brought into agreement in the moment in which it comes into the world,
   before anybody sees it: raised, struck, razed. One way for new land, old land, and a tower that fell while he was
   away.
4. **What falls is drawn with a drift**, as the End ships are, from a yard east of the docks. The top of a tower is
   lifted into it as it stands in that moment, whole sections with his blocks and the dead lamps. The eight outer
   pieces of the island lie there a second time, block for block. There are no falling blocks.
5. **She is a part of the fight and no creature of the entity store**: one value, `DragonFight`, in the session. She
   flies on curves that are known before she flies them. One function answers every question of a hit, how near two
   moving points come within one tick, so nothing slips through at 40 blocks a second.
6. **The heart leads.** In a pass her breast swings open and the heart comes first, two blocks over the ground. It is
   what kills him and what he must hit.
7. **Four towers, each a building of its own** with twelve storeys, a well, planks without a rail. The stairs are too
   long for 15 seconds on purpose, and the well is a chimney, so staying costs too. The leap is the way out: the End
   forgives falls (R626), and the first step from the arrival, a drop of eight blocks, says so.
8. **One score**: tables of `(tick, act)` for sound, flash, shake, sky and bursts, as the awakening of the ship has
   them. Bars, music and mood follow from the record in every tick, so a load breaks nothing.
9. **Light is geometry that is added to the picture.** One new batch, one pipeline, no particle system.
10. **Dying, leaving, quitting never sets the story back**, and nobody can walk out of its end by mistake: from the
    deciding hit to the landing every gate is shut.

**What is given up.** The harbour lies in the shadow of the stage until she is dead, also in the owner's world. The
stage lies some 4,000 blocks from the origin. From his first visit to the End on, the world is closed to older builds
(11.5). With wings the harbour can be reached before she is dead; its gate leads home.

### 1.1 Why the heights, against the serious rival

| way | lines | saved chunks that change | loading in the fall |
|---|---|---|---|
| the stage over the harbour, true heights (**chosen**) | 340 | 323 columns | none |
| the stage over the origin, he is carried 4,000 blocks in mid fall | 620 | those over the origin | 8 to 9 s, hidden |
| the stage in the docks, seen over the harbour by a drift, as a ship | 360 | none | none |
| a dimension of its own | 400 | none | all of it, with a screen |

The third is the rival. It lost because she, arrows, fireballs, crystals and sounds would live in the docks and need a
rule for the border of two spaces, the most delicate code there is. Its trick is kept where nobody touches anything:
for the pieces that fall.

### 1.2 Settled between the four parts

| question | the parts said | here |
|---|---|---|
| from the glass to the blast | 476, 481 | 476, and **300** since the owner's first fight (24.2): the crystal falls 112 layers in 76 ticks (gravity alone takes 75) |
| her blows at a ruin | 50, 30, 20 ticks apart | **30**, the first 60 after the blast, or as she arrives (6.3) |
| who owns the clocks | the fight; the record | **the record**. She reads it, and there is one type for it |
| what is kept of a ruin | the number of blows | **which sixths**: she may come from any side |
| the top of a tower | a second one from the generator | **the true one**, lifted out of the land (7.3) |
| by arrows, the explosion | 196, 235 to 266, 250 | **250** after the sixth arrow |
| by hand | 247 | **247**, and up to 100 more until he looks |
| the fall | 110, 181, 240, 298 | **298** ticks from the explosion, by throw and guide |
| where the pieces lie | the harbour's columns in the docks; a yard | **the yard**: her ship has those docks |
| "inside" a tower | under a roof; the whole box | **the whole box**, planks and gallery too |
| the smile's corners | dark; glowing | **glowing**: her head is nearly black (23 of 255) |
| the edge of the island | by the seed; three sines | **three sines**, so the stage is the same in every world |
| the Tally | may be taken | **read where it lies**: only a book that is an item can be taken (items/book_id.rs:61) |
| a quit in the end by hand | the end by arrows | **the end by hand**, from the tick in which she comes to him |
| the name over a crystal's bar | the tower's | "End Crystal" |

### 1.3 What none of the parts had, found while checking them against the code

1. **At his render distance the two far towers cannot be seen from the arrival.** His options say 12 chunks. The land
   melts into the fog from 173 to 192 blocks (render/fog.rs, `RENDER_RAMP_START`), counted level; the far towers stand
   178 to 209 blocks away (worked out). So **on the stage at least 16 chunks are drawn and loaded**, whatever the
   setting (4.5).
2. **The south quay is taken.** Ships that head east dock where the harbour's own ship now lies. One that sails on
   without anybody aboard would glide into her. Such a ship waits in the air until nobody sees her (9.3).
3. **Whoever comes to the stage has the house of the harbour loaded under him**, and `knows_the_dream` of the Æther
   (its 9.4) takes the standing house for a sign that he has slept there. His beds would lead into the dream before
   his first voyage. The question is asked once and kept (11.1, `knew_house`).
4. A ruin that has lost some of its sixths has at most 23 stones that hang loose for the 30 ticks until the next blow
   (worked out over all orders). No rule is needed for them.
5. **A trip inside the End empties the zones without monsters.** `travels += 1` makes `StrongholdWatch::refresh`
   (game/stronghold_watch.rs:118) report changed zones, and `tick_stronghold` hands empty ones to the entity store.
   `guard_ships` compares with what it handed over last and does nothing. So `take_gate` sets that memory to none
   (14.7).

## 2. The story

1. **He comes through the End Portal** and stands on black stone, on the stump of a pier eight blocks high, at the
   south shore of an island in the sky. Before him four towers, each with a light on its top. Left and right the land
   breaks off into two bays, and there is nothing under them. Figures stand about, black and tall. It is quiet.
2. **He steps off.** There is no stair. It is a drop that would hurt anywhere else, and here it does not. Far up in the
   north something growls. The beams light, one after the other. The tall ones turn their heads and scream, and run for
   the bays before his eyes, and go over the edge, one after the other. The music begins. She comes down out of the
   dark, passes low over the middle, and goes up to her road round the towers. Over the picture stands her bar: steel,
   with four lit studs and a padlock.
3. **She rules.** She circles, four beams run to her breast, and whoever is in the open is shot at. An arrow at her
   rings like a crystal and falls down, and the lock on her bar jumps. In a tower he has peace.
4. **He climbs one.** Books, or bridges, or a garden, or other people's rooms. Through the windows he sees her go by
   and drink. At the top a crystal as large as a hut floats over a floor of magenta glass, thin enough to see through.
5. **He breaks the glass.** It falls, with a tone that sinks, down the whole well, and the lamps go out as it passes.
   It strikes the black floor and begins to tick. Its bar runs down under hers. The stairs are too long. There are
   planks.
6. **He stays**, and ten seconds after the glass a wave of light comes up the well and throws him off the tower. He
   lands unhurt, looks up, and the ring of the blast takes five of his hearts (24.2). **Or he leaps**, lands unhurt,
   runs, and she shoots at him from afar. With every tick of the clock a thin ring of light
   runs out along the ground and dies at 40 blocks, and another climbs the well to the crown. Then the tower blows up.
   A broken crown of walls is left. She is there three seconds later, screaming, and tears it down with six blows. A
   stud on her bar goes out.
7. **Three more.** The sky turns redder with each, and she shoots sooner, and more at once. When the last ruin lies
   still the padlock falls off, the bar breaks into six magenta pieces, and she hangs over the middle with spread
   wings and an open breast, in which a heart beats.
8. **She is angry.** She comes at him, low and faster than anything, the heart first. Who stands still is dead. Who
   steps aside is brushed and flies 25 blocks. Six arrows into the heart, one in each pass. Or one blow of the hand.
9. **By arrows**: she tumbles, climbs, slower and slower, a light that he follows upward, hangs, is silent, looks down
   at him and cries, glowing from inside, folds her wings and falls into the middle of the island. **By hand**: he is
   thrown aside, she goes on over him and ploughs the ground, 30 blocks away. She turns, comes to him, lies down before
   him, lifts her head to his eyes, bows it, cries, and then she smiles.
10. **White.** He is thrown up. Under him the island breaks from the middle outward, eight pieces fly apart and sink.
    He falls past where it was. Far below one light turns, then there are many. A bell rings once.
11. **He stands on a great cloth.** Before him lies a ship. There are cranes, sheds, a lighthouse, a house with a log.
    Nobody is there. He can go aboard, and she sails out, and he falls asleep.

## 3. Every point of the owner

**The first message**

- 1 "Endermen dip and run away even over the edge. Visibly": 24 of them scream and run at her coming; at least ten go
  over the edge of the two bays 30 to 60 blocks before him, one after the other, while he looks north (6.7, worked
  out); boss music from her coming on (10.2)
- 2 "can't damage the dragon. At all ... never gets close ... fireballs": no code path from an arrow or a hand to her
  in phase one; her road keeps 66 blocks from one on the ground, 30 from one at a window (worked out); it shows: ring,
  lock (6.4, 10.1)
- 3 "arrogantly flies around receiving energy ... They are towers": circles that keep three to four beams free; towers
  of 120 layers with twelve storeys (5, 6.3)
- 4 "far larger ... brittle glass ... sound of tragedy ... floating crystal falls ... boss bar ... one visible at a
  time ... scary sound ... 20 seconds ... 40 blocks": section 7: 300 ticks from the glass, nothing
  beyond 40 blocks but for one who is still in the tower itself. "Not in the lame vanilla way": no crystal can be shot
  from outside its tower
- 5 "Whilst inside the towers, the dragon will not attack ... violently attack what's left ... *will* inflict damage":
  the box of the tower is peace until its crystal blows up; then six blows that hurt (7.4)
- 6 "Once the last tower is gone ... phase two": the lock breaks 80 ticks long, then the first pass
- 7 "fly past you at high speed ... magenta glowing heart ... six arrows. No regard for enchantments": 27 to 40 blocks
  a second; each arrow in the heart is one of six, whatever the bow (6.5)
- 8 "melee hit the heart ... one melee hit": any hand, any weapon, a window of 150 to 250 ms; a tired arm is told so,
  and he lives (6.6)

**The second message**

- 1 "hits you straight on, you are dead, but otherwise it sends you flying": within 1.6 blocks of her line dead;
  within 4.8 thrown 25 blocks far, 8 high (6.5)
- 2 "Slightly reduced gravity ... no fall damage": R626: 0.8 of the usual (`gravity_share`), `falls_hurt` false
- 3a arrows: last ascent, cry, crash into the centre, explosion, the island goes, fall, "end HARBOR": 8.1, 8.3, 8.4, 9
- "crystals atop the towers at the full y == 319": the highest cell of each crystal is layer 319
- **3b one shot: thrown away, she turns, defeat, cry, smile, explosion**: 8.2: 30 blocks lie between them when she turns

**What the lead had proposed**

- **four different towers with windows to see her drink**: 5; from storeys 1 to 12 she is in sight from 30 to 100 of
  100 places (worked out)
- **staying at the top is no way out**: the fire comes up the well, and the floor goes from under him (7.2, 7.3)
- **a locked bar, then six pieces**: 10.1
- **death does not reset**: 11; as long as she lives he wakes on the arrival stone (11.3)
- **beating her opens the way to the ships, nothing of his is locked away**: 4.4, 9.3, 11.5

## 4. The place

### 4.1 Drawn to scale

One sign is 6 blocks across and 10.7 layers. `#` rock, `T` towers, `*` crystals, `=` the harbour, `s` a ship.

```text
 309                TT*TT                 TT*TT
 288                TTTTT                 TTTTT
 267                TTTTT                 TTTTT
 245                TTTTT                 TTTTT
 224                TTTTT                 TTTTT
 203                TTTTT                 TTTTT
 192       #############################################      the ground: layer 199, he stands at 200
 181          #######################################
 171                ###########################
 160                         #########                         lowest rock 158
 144  - - - - - - - - - - - - - - - - - - - - - - - - - - - -  THE LID: from here up all belongs to the stage
 128  - - - - - - - - - - - - - - - - - - - - - - - - - - - -  from here down all belongs to the harbour
  96                                                  |
  75                                               ssssss
  64                   =====================       ssssss      the quays: layer 72
  43                        ===========
   0                                                           who falls off the stage is caught from 150 to 128 (8.5)
```

### 4.2 The five rules

1. **The middle of the stage** is the corner of four chunks that lies nearest to `Harbour::centre()`, at most 8 blocks
   off on each axis. So its chunks are the same in every world: 248 with rock, 323 with those that its lamps can
   reach (worked out).
2. Layers 144 to 319, sections 9 to 19, belong to the stage and to nothing else.
3. Layers up to 127 belong to the harbour. Section 8 between them stays empty, so no lamp of the one reaches the
   other.
4. The rock stays within 145 blocks of the middle. `CLEARING` (gen/harbour.rs:39) keeps islands 176 away.
5. No two towers share a chunk, rubble included. They stand 128 apart.

### 4.3 What the height touches

`DimensionHeights::END` becomes 320 high. The four new sections come on top, so no layer changes its number. All
places go by the heights they are given (list in world.md, 3.1) but these:

- `World::check_new` (world/world.rs:235) panics for a saved chunk of 16 sections. `Session::adopt`
  (game/session.rs:1267), which every chunk of a save passes, calls `Chunk::grown_to` first: missing sections come on
  top, air, in a `Full` chunk with light 15, which the old top layer had too. Nothing is lit or meshed anew, the chunk
  does not count as changed, and files with both kinds side by side are the normal case.
- `quiet_zones` (game/session/moorings.rs:176) builds its columns up to the top of the world. All of them end at layer
  143 from now on, or the zones of the harbour and of its ship would take every hostile creature off the stage.
- `Chunk::scan_down` (world/chunk.rs:294) passes over an empty section, or each chunk that is read costs 49,000 reads.
- `DimensionType::AETHER` takes a constant of its own, `DimensionHeights::AETHER`, 256 high.

A section of air holds 532 bytes on disk; a file of his harbour grows by a sixth when it is next written.

### 4.4 The ways in and out

| from | when | leads to |
|---|---|---|
| End Portal of a stronghold or sanctuary | she lives, or was never met | the arrival on the stage, looking north |
| the same | she is gone | the harbour, before its gate, looking south |
| the exit, behind the arrival, on the ground | the stage stands | home (`leave_end`, game/session/travel.rs:223) |
| the old gate beside it, on black stone | he had been in the End before | (100, 50, 0), the platform of today |
| the gate on a magenta floor, on its other side | he knew the house at the harbour | the harbour, before its gate |
| the gate of the harbour, and the bath of its house | always | home |
| the old gate at the harbour | he had been there before, or she is gone | (100, 50, 0) |
| the old exit at (0, 65, 0) | always | home, unchanged |
| the edge of the stage, a shaft through it | she lives | the arrival again (8.5) |

- **In the middle of the stage stands no portal but one that has gone out**: the bedrock of the exit, nine cells of
  Crying Obsidian in it. All ways cross there, she hangs over it, and she falls onto it: nobody shall leave the End by
  a step while he looks up at her.
- **From `K` to the landing (8) every End Portal of the End is shut**: `tick_portal` does nothing.
- **A trip from gate to gate inside the End saves first**, as every other trip does (`take_gate`, 14.7).
- **The old main island stays in the generator**, with causeway and exit, in new worlds too: up to four ships lie
  round it, and the old gate at the harbour makes it the first goal of one who has won.
- "Had been there before" is asked once, when this build first opens the End, and kept: whether chunk (6, 0) of the
  platform is in the save. So is "he knew the house" (11.1).
- **One way to set him down.** Arrival, cloth, gates and the net of 8.5 all go through `stand_at(cell)`: that cell if
  his body fits there, else the nearest free place to stand within 8 blocks, else the two cells are cleared and drop
  what they were. A stone that the story writes (rubble, a new wall, the town) and that would lie in his body waits
  until he is out of it.

### 4.5 Who may be there, and how far one sees

- **No natural spawning on the stage.** Chunks of the End have the biome Plains (gen/end_terrain.rs:87), and
  `attempt_chunk` (mobs/natural_spawner.rs:301) works through its list wherever the light is 0: in a tower whose lamps
  are out. `guard_ships` (game/session/moorings.rs:156) hands one value to both `set_no_spawn_zones` and
  `remove_hostiles_in`. From now on it hands `quiet_zones()` and the box of `story_no_spawn()` to the first and
  `quiet_zones()` alone to the second, and remembers both. So nothing comes by itself, and what he brings stays.
- **Sixteen chunks.** While he is on the stage (`is_on_stage`), on the way to it (`Landing::Stage` waits) or falls
  from it (`Falling`), `Session::drawn_distance` (of the Æther) gives the setting, but at least 16; renderer and
  `load_radius` both go by it. That is 1,089 columns in place of 625, nearly all of them empty: some 1.5 s more of
  loading (estimate from the rates of R584), and hardly a face more. Once he stands at the harbour the setting counts
  again; what goes then is void.

## 5. The island and the towers

**The program of section 19 is the plan.** `stage()` builds it, `stage_map()`, `storey_plan(name, k)`,
`outside(CUTS[name])`, `cut(name)`, `wreck(name, step)` and `shard_map()` draw it. Coordinates: `x` east, `z` south
from the middle; a cell of a tower is `(u, h, v)`: `u` east, `v` south of its middle before it is turned, `h` layers
over 199.

**The island**: End Stone, 272 across, flat top at 199, 40 layers thick in the middle, roots of stone under it, hills
up to 12 high at the rim. In the south two bays (`BAYS`) are bitten out of it, 28 blocks round, so that the edge lies
30 to 60 blocks before one who arrives, left and right of his look. **The arrival** at (0, 208, 118): 9 by 9 of
Obsidian on the stump of a pier, eight layers over the ground, looking north, and no stair. So the first thing that
everybody does here is to fall eight blocks and find that it costs nothing. Behind it on the ground, all in reach on
foot: the exit (`EndExit`, gen/end_exit.rs), left and right of it the gate to the harbour on a floor of magenta wool
and the old gate on black stone (4.4), and over them what is left of an arch. Paved ways lead to the middle and from
there to each door, pairs of broken pillars every 11 blocks as cover. In the middle the exit that has gone out. Two
barrels with arrows (`Quiver`): at the foot of the stump, and at the broken ring round the middle, for phase two.

**What the towers have in common.** Floors at `h` 4, 12, .. 100: storey 0 the hall, storey 12 the gallery under the
open sky. Flights of 8 steps, 3 wide, at least three free cells at both ends of every row (376 ends counted). A door 5
wide up a grand stair. A well of 5 by 5 from the glass to the obsidian floor at `h` 4, on each storey with a rail that
has a gap. The brittle glass is `StainedGlass(Magenta)`, 5 by 5, at `h` 116 (layer 315), and stands nowhere else on
the stage. The crystal floats in 3 by 3 by 4 cells over it. A ledge on the far side is where the last stair ends: the
glass is in reach. Lamps are `ShipLamp`, which nobody can break. Planks stick out over the void without a rail.

| tower | k | what it is | steps from door to glass |
|---|---|---|---|
| **the Archive**, north west | 0 | square, lancet windows, shelves; the Tally on storey 8 | 227 round the walls |
| **the Fork**, north east | 1 | two dark blades, violet glass between them from ground to crown, eleven bridges | 286 |
| **the Garden**, south east | 2 | eight sides, no walls, columns, chorus on every floor | 186, in the wind |
| **the Stack**, south west | 3 | twelve houses, each a quarter turn on | 140, through other people's rooms |

**Inside** means the box of a tower, 14 to each side of its middle, `h` 5 to 120: hall, storeys, gallery, rim, planks,
ledges, balconies. On the steps before the door he is outside. After the blast there is no inside any more.

**Blocks**: none is new. The roles of the program become states as follows; stairs face the way up, walls and bars
join as in 12.4 of the ship.

- `purpur` `pillar` `bricks` `end_stone`: `Rock` of `PurpurBlock`, `PurpurPillar`, `EndStoneBricks`, `EndStone`;
  `beam_x` `beam_z`: `Rock(PurpurPillar)` with its axis
- `dark` `dark_edge`: `Rock(PolishedBlackstoneBricks)`, `Rock(PolishedBasalt)`; `obsidian` `crying` `bedrock`
  `portal`: `Obsidian`, `CryingObsidian`, `Bedrock`, `EndPortal`
- `up_*` `up_*_dark`: `RockStairs(PurpurBlock)`, `RockStairs(PolishedBlackstoneBricks)`; `rail` `rail_dark` `bars`:
  `RockWall(EndStoneBricks)`, `RockWall(PolishedBlackstoneBricks)`, `IronBars`
- `glass` `violet` `brittle`: `Glass`, `StainedGlass(Purple)`, `StainedGlass(Magenta)`
- `lamp` `rod` `lantern` `froglight` `brazier`: `ShipLamp` lit, `EndRod` upright, `Lantern`, `PearlescentFroglight`,
  `Brazier` lit; `candle` `candle_dead`: `Candle`, 3 of them, lit or not
- `log` `crate`: `StrippedLog(Cherry)`; `plank` `spruce` `oak`: `Planks` of Cherry, Spruce, Oak; `chorus` `flower`:
  `ChorusPlant`, `ChorusFlower`
- `cloth` `cloth_mark` `bale`: `Wool` White, Magenta, LightGray; `pillow` `blanket`: `WoolSlab` White, Purple; `rug`
  `carpet`: `Carpet` Purple, LightGray
- `table`: `RockSlab(PurpurBlock)` on top of its cell; `chair`: `RockStairs(PurpurBlock)`, its back away from the
  table
- `shelf` `stove` `loom` `chain` `pot`: `Bookshelf`, `Smoker`, `Loom`, `IronChain`, `FlowerPot`; `chest` `barrel`
  `lectern` `bell` `cake` `door` `water` as they are called
- `roof` of the new houses: `Rock(PolishedBlackstoneBricks)`; the old house keeps its own (`house_plan.rs`)

**The rule of the house** (9.2) lies on the last floor before the crown in the two towers that stand nearest to the
arrival: in the Garden on storey 11, and in the Stack in the room that is empty and swept.

**What was checked** (the program, run again for this file): every storey and the rim of the glass is reached on foot
without a jump; no trap; from the arrival 47 to 94 of 100 parts of each crystal are in sight; no cell over 319; the
ground is reached from the stump by a drop and in no other way.

## 6. The dragon

### 6.1 Her body

**The program of section 20 is the model.** Her picture (`entity/enderdragon/dragon.png`) was read to the last texel:
17 nets laid out as `box_faces` lays out a box (render/skin_faces.rs:57), and two flat webs (`NET`, `WEB`). In this
picture the rows of an under side run from back to front, which `spot` and `cut` have right. One texel is 1.5 / 16 of
a block: she was 22 blocks long and 26 across, her head 1.5 (now 70, 65 and 8.2: 23 and 24.1). Points are (to her
left, up, ahead) **from the heart**, since the heart is what her flight steers. `body(c)` gives her 71 pieces, 67 boxes
and 4 webs, 406 faces, for a pose `c`.

- **The breast**: roof, floor and two cheeks, and two plates on hinges at the sides that open by 112 degrees.
- **The heart** has no picture in any pack: five boxes, 14 wide, 13 high, 8 deep: two lobes 6 by 5, a belt 14 by 3, a
  wedge 8 by 3, a point 4 by 2, within `HEART`. FF5AD8, edges A81E8C, one lobe FFD0F4. A beat grows it to 1.14 of its
  size within 3 ticks and back in 8.
- **Poses** `GLIDE`, `UP`, `DOWN`, `DIVE`, `LIE` are handfuls of angles and are mixed angle by angle.
- **What moves**: the wings run from UP to DOWN and back in 40 ticks, 31 in anger, 25 in a climb over 15 degrees (28,
  22 and 18 before R700), and stand in GLIDE in a descent; the hand follows the arm by an eighth of the beat; at the
  top of each beat the fight says `Flap`. Bank: `atan(speed * turn / 0.05)`, 55 degrees at most, a fifth of the way each tick. Neck and tail bend
  with the way: the head by the turn of the next 8 ticks, a slow wave of 3 degrees down the tail. In phase one the
  head follows him, 60 degrees to a side and 45 down. In anger the jaw stands at 14 and the neck trembles by 1.5.

### 6.2 Her face, and how she is drawn

`DragonFace`, five numbers from 0 to 1: `jaw` (35 degrees), `corners`, `lids` (the LOWER lid over the eye), `bow`
(head sunk 20 degrees), `tilt` (12 to one side). Seen from the front on 16 by 16 texels: eyes in rows 4 and 5, columns
2 to 5 and 10 to 13; the snout before rows 7 to 11, the jaw before rows 12 to 15, both at columns 2 to 13.

```text
 calm, jaw .1          defeat                 THE SMILE
 ################      ################       ################
 ################      ################       ################      O  lit eye, D243F4
 ################      ################       ################      M  the line of the mouth, the same colour at 0.8
 ################      ################       ################      #  the head
 ##OOOO####OOOO##      ################       ##OOOO####OOOO##
 ##OOOO####OOOO##      ##OOOO####OOOO##       ##O##O####O##O##      the lower lid comes up in the middle: two arches
 ################      ################       ################
 ################      ################       ################
 ################      ################       ################
 ################      ################       ##M##########M##      corners, third step
 ################      ################       ###M########M###      second step
 ####MMMMMMMM####      ######MMMM######       ####MMMMMMMM####      first step: the slit between snout and jaw
 ################      ####MM####MM####       ################
```

- **The line of the smile glows.** Six small plates in the colour of her throat, one hair before the snout, and three
  on each flank, so that the same line is seen from the side. The lids are plates in the colour of the head before the
  eye texels.
- Eyes, throat, mouth line and heart are recorded after the darkening (`darken_since`, render/flat_batch.rs:107). All
  else takes `light.sample(0.0, 15.0)`, never the light of a cell, and an overlay of 7A4FA0 at 0.16, in anger C22CA0
  at 0.16, before her end white from 0 to 0.9.
- **One way for both ways of drawing**: `SkinFace`s in the world batch, as `push_wing_pair` does it. `push_plates`
  gives each side of a box its own rectangle and leaves out the sides that look away. A web is one face, seen from
  both sides.
- **She is never lost in the fog.** When her heart is farther than 0.85 of the render distance, all her corners are
  drawn nearer to the eye by one factor: the same picture, before the fog. Crystals get the same.
- For a pack without her layout the nets show whatever is there. Without any picture: flat 1C1424 with the eyes.

### 6.3 Her flight

A leg is a curve of the third degree with place, direction and speed at both ends and a number of ticks (`Leg` in the
program). It is only taken when it holds in each of its ticks: the turn, the speed, the distance from every tower that
stands, the distance from him. All figures below are worked out by the program.

- **Phase one**: two rings, 34 blocks from the middle at 70 layers over the ground and 150 at 88 (52 and 124 before
  R701). Each leg goes 35 to 80 degrees on, to one of them by lot; the last try stays on its ring, which is always free.
- **While the clock of a crystal runs** she is afraid of it, and yet she wants the ruin: of her ways, also the other
  way round, she takes the one that keeps her farthest from its tower and from whose end she can still be there at 360
  (`shy`, `to_ruin`). Worked out over 80 runs: until the blast never nearer to the crystal than 40 blocks, 64 at the
  median; she sets out at 166 at the median, and is there at 360 in 78 of 80, at 440 at the latest. She goes on
  shooting (6.4) and falls silent for the last 100 ticks before the blast. "It never gets close to you" holds here
  too: a way that comes nearer than 30 blocks to him is taken only when there is no other. The program does not know
  him in these runs; that is for the test of D6.
- **Her coming**: from layer 349 in the north, 168 ticks down to 42 layers over the middle, a roar, 114 up to her
  ring.
- **A ruin**: onto a circle of 40 blocks round it, a blow at each of its six sides, 30 ticks apart, and up again.
  Several ruins wait in a row.
- **A pass** (phase two): she chooses among 48 ways in, one from each side: the way in, the line, the climb. **She
  follows a man who runs**: she lays the way to where he will be when she roars if he goes on as he does, and every 10
  ticks she lays it anew from the place where she is, to his place and his run of that moment, from the side that she
  has chosen or the next free one beside it (`way_in`). If there is none she keeps the way she has.
- **At the roar** the line is fixed (`the_line`): straight, at her speed `v`, from where she is to his place plus half
  of what he runs in 40 ticks. It is taken only when it is 32 to 50 ticks long and neither it nor the climb behind it
  comes within 8 blocks of a ruin. Else she breaks off: over him, up, round again (`off_again`). No leg of hers turns
  more than 6 degrees a tick or comes within 8 blocks of a ruin. Five rays along the line must be free. In her
  first two passes she comes from where he looks.
- **Worked out before she had grown** (24.1 has it for today) for one who stands, walks, runs, and runs with a sharp turn every 7 seconds, 60 passes each at 6, 3
  and 1 parts (`check_passes`): the line has 24 to 33 ticks and is flown at 0.98 to 1.04 of `v`, so the times of 6.5
  and 6.6 hold for all of them. On the way in she is faster, at most 1.7 `v`. Broken off are none for one who stands,
  1 in 60 for one who runs, 6 to 8 in 60 for one who turns. From pass to pass 11 to 16 s on the mean, 5 to 8 of them
  from her choice to him.
- **He hides** (no way after 4 rounds, or three lines broken off): she stops above him at 40 layers and spits three
  fireballs that break End Stone.
- **Rays go from his eye to her**, never the other way: `World::raycast` ends without a hit at the first cell that is
  not loaded (world/collision.rs:142), so what lies beyond the loaded land counts as free.
- He is dead, away, a spectator or under the stage: she has no foe and circles.

### 6.4 Phase one

- **Fireballs**: at one who is outside a tower, on the island, and whom she sees; not in the first 60 ticks after he
  steps out. **Salvoes of two balls, one more for each glass that is broken**, five at most, 8 ticks apart, and the
  pause falls with each glass: 45 to 75 ticks, 40 to 65, 35 to 55, 30 to 45. Straight, without weight, 1.8 a tick.
  Every other ball goes to where he will be, the others half as far and a third farther. Her jaw opens 12 ticks before.
  A burst leaves embers for 100 ticks. **Who stands is struck, who runs straight on is struck, who changes his way goes
  free.** No blocks break in phase one. (R722, "the dragon needs to be more aggressive": before, one to three balls
  each 60 to 150 ticks, 1.4 a tick, and one who kept walking was hardly ever hit.)
- **So the leap is contested.** She shoots while a crystal ticks, until 100 ticks before the blast, tears at the ruin
  without a shot, and shoots again on her way up. Who steps out 60 ticks after the glass at the latest is met by one
  salvo and the beginning of another: 3, 4, 5 and 5 balls for the first to the fourth tower, from 132 on (R722; before
  it was one of 1, 2, 3 and 3, 24 of 24 cases in the program). Until R703, with a clock of 476, it was two. Her silence
  begins with the push at 200, so whoever is thrown is not shot at as he falls, and no ball strikes one whom the blast
  has left half a heart.
- **The wind of her wings**: who flies at her comes no nearer than 34 blocks (24.1) and is thrown 13 back, unhurt.
- **An arrow at her** rings (`GlassyRing`), loses all but 0.15 of its speed and falls down, to be picked up. The beams
  flare for 5 ticks, the lock on the bar jumps.

### 6.5 Phase two: the pass

`segment_gap(a, b)`: the least distance of two segments. For two points that move in one tick it is asked with the
segment of their difference.

| question | first segment | second | is it so |
|---|---|---|---|
| does the arrow meet the heart | arrow minus heart, over the tick | the point 0 | at most 2.2, from before her |
| does she hit him | heart minus his feet, over the tick | his body, 0.3 to 1.5 up | at most 3.1 |
| does his blade meet the heart | heart minus his eye, over the tick | his look, 3.0 long (Creative 5) | at most 3.0 |

- **One call answers for a tick** (`DragonFight::tick`): she moves, the blade is asked, then the arrows in the order of
  their share of the tick, then the hit, which falls away when blade or arrow struck. **A tie is his.** Without a foe,
  dead or away, every arrow rings and none counts.
- **Timing**: the plates open 64 ticks before she is there; at 40 before she roars and her line is fixed on where he
  is plus half of what he runs until then; they shut 10 after. Who stands is dead, who runs on in a straight line is
  brushed, who changes his way after the roar goes free.
- **Straight on** (3.1): `DamageType::Rammed`, 10,000 points, past armour, shield and effects. Creative players and a
  totem survive it, by the rules that `Player::hurt` has for every kind (player/player.rs:1202, :1265), and are
  thrown.
- **The brush** (over 3.1 to 7.2) is told in the tick in which he comes to lie behind her heart: 4 points and a throw
  of 2.4 along her way and 1.1 up. A shield takes the harm and half of the throw. To 11.4 blocks a gust, 0.5 aside.
- **Never over the edge by her doing**: a throw that would end nearer than 10 blocks to the edge (`StagePlan::to_rim`,
  which knows the bays) or within 6 of a gate is turned toward the middle.
- **An arrow in the heart** takes one of six parts, whatever bow and arrow, and is used up. The heart shuts: **one
  arrow, one pass.** Struck 8 ticks or more before she is there, she swerves and the line is broken off: hitting is
  the defence too.
- With each part she is faster: 1.55 blocks a tick, 0.13 more for each. All other arrows ring on her (28 balls along
  the same joints that draw her).
- `EntityStore::flying_arrows` gives both ends of the step of each arrow that flew in this tick, also of one that stuck
  at its end: `fly` (mobs/projectile.rs:98) sets `prev_pos` before both ends from now on. Today it does so only for an
  arrow that met nothing, and one that goes through the heart into a wall behind it would not count.

### 6.6 The blow by hand

He clicks while the heart is open, and within that tick or the next his look passes within 3.0 of it and no block is
nearer (`block_nearer`, game/session.rs:2026). Any hand, any weapon. **The arm must have been at rest for 10 ticks**,
or hammering would always win. That count is the fight's own. Worked out: 250 ms to click for one who stands in her
way, 150 to 200 for one who stands 2 beside it.

**He is told, and it costs him the pass and not his life.** A blow that meets the heart with a tired arm rings
(`GlassyRing`), throws a shower of sparks from it, and makes the hit of this pass a brush, however straight she comes:
he flies, lives, and knows that he touched her. While a pass is on its way the small bar under the crosshair
(`attack_indicator`, render/hud.rs:809) shows the rest of the arm when it is the smaller of the two. A swing within 9
blocks that misses makes the heart flinch, 0.8 of its size for 4 ticks: the hint that a hand is enough.

### 6.7 The Endermen

Not creatures of the store yet but figures of the scene (`EnderShade`), 24 of them: a real one touches some twenty
files, and the scene needs only that they stand, are afraid and go. **They stand for his eyes** (`shades` of the
program): four close before the stump, 12 to 20 blocks away; ten in a loose half circle 18 to 45 blocks before him;
ten farther off, 22 to 110 blocks from the middle. None stands within 12 of him, and they look at one who is within
16. From tick 60 of her coming they are startled: the head whips round, the jaw drops, a scream. **The first four run
past him to the bays, the ten to the shore of the bays that faces him**, each on his own side, at 0.42 blocks a tick,
arms up, over the edge without a stop, and fall, one after the other, some 17 ticks apart. Worked out over 300
draws: at least ten leap nearer than 70 blocks and within 62 degrees of a look to the north, at the ticks 95 to 263,
22 to 40 pixels tall. The last ten run straight outward, round a tower in a bow, all within 60 ticks. Of these one in
four vanishes once on the way and stands 12 to 20 blocks farther out. Who strikes one or comes within 3 blocks finds
it gone. After a load, and in phase two, there are none.

Boxes on a sheet of 64: head net (0, 0), lower jaw (0, 16), both 8 by 8 by 8; body (32, 16), 8 by 12 by 4; limbs (56,
0), 2 by 30 by 2; 50 texels high, 1/16 of a block each.

### 6.8 How one learns it without a word

The crystals feed her: beams run to her breast. She cannot be hurt: a ring and a lock. **One can leap**: the first step
from the arrival is a drop of eight blocks that costs nothing, there are planks without a rail, and the rule of the
house says it in words. The crystal is not the target: struck by hand it rings, swings, and the ring runs down into
the glass, which shivers with light. The glass is the way: it is the only floor one can see through, and the crystal
floats on nothing else. One has to run: the clock ticks faster, the ring of light dies at 40 blocks, the other one
climbs the well after him, she herself keeps away. The heart is the place: it is the only lit thing on her, shown for
2 seconds when the lock breaks, and it beats. Step aside: the first two passes come from where he looks. A hand is
enough: the heart flinches, and rings under a tired arm.

## 7. The crystal and the fall of a tower

`Tower::clock` counts the ticks since the glass broke; after the blast it counts anew. Everything one sees of a
crystal is a function of that clock (`CrystalPose::of`).

### 7.1 The crystal

The picture of the pack on a sheet of 128: frame (0, 0) and core (64, 0), 16 by 16 by 16 each. The core at 1.6 blocks,
one frame at 2.2 and one at 2.9, turning against each other once in 160 and 240 ticks, and round the core ten points
like those of an amethyst cluster, 0.4 by 0.4 by 1.2 to 2.0, cut out of the core's net. 2.9 wide, 3.9 high. It rises
and sinks by 0.15 in 80 ticks.

**Struck, it answers and says "not me, that".** An arrow whose way meets its box, and a blow whose look meets it within
reach with no block nearer, ring. It swings by 8 degrees and is still after 20 ticks, and the ring runs down into the
glass, which is lit for 5 ticks. Nothing else happens. The arrow is thrown out of the lantern, away from the middle,
at 0.4 of its speed and never downward, so none comes to lie on the glass.

### 7.2 By ticks from the glass

- **0**: all 25 panes go. The beam breaks and runs up to her; she is thrown 4 blocks out of her circle and cries
- **0 to 76**: the crystal falls: `112 (t / 76)^2` layers after `t` ticks, turning over; 6 points, once, for one in
  its way. The lamps over `h` 12 go out layer by layer as it passes, at most 13 in a layer
- **76**: it strikes the obsidian, leans by 25 degrees; its bar begins to run down
- **76 to 300**: its clock
- **180 to 200**: **the wave** climbs the well, a column of light with a ring at its head
- **200**: **the push** (24.2). Whoever is on the crown is thrown off it and comes down unhurt 27 blocks from the
  middle, 9 to 28 ticks before the blast
- **300**: **the blast.** Its ring runs outward at 7 blocks a tick, and the harm with it: 10 points up to 37 blocks from
  the middle of the floor to the middle of his body, from there evenly down to nothing at 40, kind `Magic`; never his
  last point; no wall helps; a push of `2 (1 - d / 40)` level and half of it up. **The well is a chimney**: for one who
  is still in the box of the tower (`TowerSite::body`), at whatever height, `d` is 20 at most, and he is thrown outward
  from the middle, 1.6 level and 0.6 up
- **360, then every 30**: her six blows, one at each sixth of the ruin. The first falls when she is there, never
  before 360; in 2 of 80 runs she comes more than 30 ticks later, at 440 at the latest
- **510**: the ruin is `Down`; a stud on her bar goes out

The rules behind it:

- **The glass is watched, not hooked**: in each tick in which he is within 160 blocks the story looks at the 25 cells.
  One that holds no magenta glass any more breaks the tower's glass, whatever took it: who did that has been up there.
  **An arrow that sticks in it counts only while he stands in the crown of that same tower** (its box, from `h` 100
  up). From anywhere else it rings and is thrown off, as from the crystal. Without this rule one climb would do for
  three towers: from the rim or a plank of one a full bow reaches the next, 128 blocks away (worked out).
- **It looks only at glass that is there.** The panes of a tower lie in four chunks. They are looked at when all four
  are `Full` and their patches say raised, and not while the loading screen or an `Arrival` waits. A cell that reads
  `None` is no answer. Otherwise the two near towers would fall by themselves at the first arrival, since new land has
  air there until it is raised.
- **The way out**, worked out from the ledge at the glass, he sets out after 10 ticks:

| what he does | at 300 he is | harm, bare or in armour |
|---|---|---|
| stays on the crown | thrown off at 200, on the ground at 272 to 291, 27 to 36 blocks away | 10 |
| comes back to the crown after the push | in the box | 10, and thrown out |
| runs or walks down the stairs, 80 steps | in the box | 10, and thrown out |
| leaps from a plank at 60, runs | more than 40 away since tick 166 | 0, under her fireballs |
| steps off a plank at 60, runs once he is down | more than 40 away since tick 222 | 0 |
| steps off at 160 | 35 away | 10 |
| leaps at 199 at a sprint, steers and runs | 40 to 41 away as the ring comes | 0, by a hair: he has understood |
| leaps down the well at 10 | 40 steps to safety, 11 s in all | 0 |

- **Several at once**: each has its clock. The bar shows the one with the least time left.

### 7.3 The stones of a tower

`TowerLook { blown, struck }` says what stands: all of it; what `wreck(name, 1)` leaves, a broken crown of walls 25 to
40 high; and in each sixth that she has struck what `wreck(name, 2)` leaves, 4 to 13 high. The sixth of a column is
`min(5, floor((atan2(dz, dx) + pi) / tau * 6))`, `dx` and `dz` in the land from the middle of the tower.

- **The top is all over 40 layers up**, and that is just the sections 15 to 19 of the four chunks of a tower (worked
  out: no stone of a ruin stands over `h` 40).
- **At 300** `World::lift` puts these 20 sections as they are, blocks and light, his own and the dead lamps, into four
  empty chunks of the yard, and they are drawn in their place, cell for cell over the true ones.
- **At 306** the copy lets go and goes down as one piece: `0.032 u^2` layers after `u` ticks, as fast as he falls
  himself, into its own dust and the ground, and is gone after 60. In the same tick `World::raze(pos, 15..=19, ..)`
  empties the true ones, and the light of the twelve chunks round them, where these sections are bare, becomes that of
  the open sky. **Nothing is seen twice.** What stands under `h` 40 goes by `set_block` with `SetBlockFlags::LIGHT`,
  500 a tick from the top down: 2,096 to 3,114 cells, 7 ticks at most.
- Are the four chunks of the yard not there (a command in the first seconds), the top goes at 306 without a copy.
- **What lies in a container of the tower spills when its cell goes** (`lose_entry`, game/session.rs:2641), his own
  things and the stock alike, and lies in the rubble. So the 64 arrows of the Stack are not lost with it.
- A cell under `h` 40 changes only where it still holds the KIND of block that the plan had there. **Kinds are
  compared, never states**: a lamp that has gone out, a rail beside which somebody dug, a barrel that stands open are
  still the plan's. What he has built or dug there stays his; what he built over `h` 40 goes with the top.
- Each blow changes 117 to 775 cells, in one tick.
- **A ruin that she has not struck for 900 ticks falls by itself**, so the story can never stand still.

### 7.4 Harm at a ruin

Within 9 blocks of the place of a blow 8 points and a throw outward (1.4, 0.6); within 16 of the middle of the tower
falling stone, 3 points at most once in 20 ticks. A shield can stop the blow. Inside or outside makes no difference
now.

## 8. The two ends, the wreck, the fall

`K` is the tick of the deciding hit, `W` that of the explosion. **Nothing hurts him from `K` to the landing**, in no
way but `/kill`, not even the void: `tick_story` sets `Player::spared` in each of these ticks and clears it at the
landing. It is a flag of its own: `sheltered` of the Æther ends as soon as he strikes. At `K` the fight drops its
balls and embers. **At `K` and at `W` he is set out of a boat** (`leave_boat`), and boards none until the landing.
**All gates are shut** (4.4). He keeps hands, eyes and feet throughout; nothing is taken from him but being thrown.
Light and sound by ticks: 10.6.

### 8.1 By arrows

| from | she |
|---|---|
| 0 | tumbles: roll 70 degrees and back, legs loose |
| 24 | **the last ascent**: 126 ticks to 81 layers over the middle, by the way that turns least (`ascent`) |
| 150 | hangs 12 ticks without a sound. Her head turns down to him |
| 162 | throws it back and **cries**, glowing from inside (`glow`), breast and webs; the heart flares once |
| 217 | the heart goes out, she folds her wings and falls, head first, turning: 0.10 a tick faster, to 3.3 |
| 250 = `W` | the middle of the island |

At the cry she is 331 of his 2,050 pixels wide for one who stands 40 blocks aside, 371 from right below (worked out).
At 118 layers, as it was first drawn, she would have been a black speck of 90.

### 8.2 By hand

| from | she |
|---|---|
| 0 | he is thrown away from her, 2.6 out and 1.0 up, 27 blocks, to his side. Her wings fly up. The heart stops |
| 0 to 34 | she goes on over the place where he stood and ploughs the ground, 34 blocks, in `51 / v` ticks |
| 34 | turns to him where she lies, 44 to 47 blocks from him |
| 44 | one leg of 26 ticks to the place before his eyes; there she lies down (pose LIE) |
| 70, 96, 150 | head sunk; head back and the cry; down again |
| 186 | **the clock waits** until he has had her within 30 degrees of his look for 5 ticks, 100 at most |
| 187 to 216 | **the smile** (R649): she turns her head aside over 14 ticks, until he sees her one eye; from 197 the lid rises over 8, from 202 the corner of the mouth over 14 |
| 247 = `W` | she explodes |

**Their ways part**: he is thrown 100 degrees off her way, to the side where he stands. For all six speeds and both
sides (`check_hand`) no piece of her comes nearer to his eye than 3.4 blocks from the 5th to the 44th tick, and he
sees all of her turn in the dust. Would his throw end within 10 blocks of the edge, he goes to the other side. Her
plough ends 14 blocks before the edge and 14 before a ruin, sooner if it must, turned away from him by up to 60 degrees
if that gives her more room.

**Before his eyes, once.** The place is taken at 44 from where he stands and looks: the tip of her snout 2.6 blocks
before his eye, level, in the direction of his look, whatever its pitch. The heart is 23.5 blocks behind that tip and
3.0 over the ground there (R700; 9.4 and 1.2 before). A block in the way: the nearest free side of 30, 60 or 90 degrees. **Then she lies still.**
Only neck and head follow him, 60 degrees to each side and 30 up, 4 degrees a tick, so that her eyes stay at the
height of his. He looks away or walks off: after 20 ticks of waiting she growls softly from where she lies. After 40,
if he is more than 12 blocks from her snout or has his back to her, she drags herself after him, once, in 40 ticks,
with the dust of it, to the place before his eyes of that moment. At his field of view of 109.6 degrees her head is
260 of his 1,286 pixels high and her mouth 230 wide. **She is lit and the world is not**: mood `HUSH`, and behind her
head the halo of her own heart.

### 8.3 The wreck, the same for both

- **0**: the record becomes `Falling`; the fight is dropped. Whoever is less than 40 blocks over the stage and does
  not fly is thrown 61 blocks up. All that lies on the stage is set down round the cloth
- **0 on**: the cloth and its eight neighbours are kept loaded, from `LockBreaks` on (`story_rects`)
- **0 to 60**: **the ring** runs outward, 2.4 blocks a tick. Behind it the island is razed; the eight outer copies
  stand in its place
- **0 to 71**: the stones go, chunk by chunk, nearest first, 4 ms a tick at most
- **62**: the copies let go: `out = 1.8 (w - 12 + 12 e^(-w / 12))`, `down = 0.004 w^2`, a tenth more or less by the
  number, `w` ticks after it. They go at 282
- **75 to 145**: the light of the harbour's columns evens out, 5 chunks a tick

The rules behind it:

- The middle piece, 46 blocks round the exit, is what she blows to dust: it has no copy.
- **None of the pieces** comes nearer than 42 blocks to him on his own level, and none is under layer 128 before it is
  52 blocks outside of the ships at the quays (worked out).
- **`World::raze`** empties sections of a chunk at once, here 9 to 19, forgets what the lists of the world hold of
  them, and works the columns of sky out directly. By `set_block` it would be 1.1 million blocks and the light of 7
  million cells.
- **In a mixed chunk**, one in which something of his lay before the stage was raised, `left` holds every cell whose
  kind the plan has there in none of its looks (whole, blown, struck): it stays, in the air if need be. What he builds
  on the island while it stands goes with it.
- **What lies in a chest of his is spilled first**, and that holds for a chunk that is read from the disk too: `agree`
  takes the entry of every cell that it changes out of the `LoadedChunk`, or it would hang on a cell of air for ever,
  and a burning furnace would end the game (`with_value` asks AIR for `Lit`, game/session.rs:1643). While the stage
  stands these stacks fall where they were. From `Falling` on they come down round the cloth, with every thing that
  lies in the chunk from layer 144 up. Until the cloth is `Full` they wait in the session; before a save and before he
  leaves they fall at his feet instead.
- **The yard**: chunks from x 393,216 on, east of the docks of every ship (`DOCKS_FROM` + 4,194,304,
  gen/great_ship.rs:191). Twelve places: 0 to 3 for the tops, empty until `lift` fills them; 4 to 11 the outer pieces
  with ways, hills and ruins on them. Never saved. Loaded ahead by `kept_rects`: the four small ones while he is on
  the stage and their tower is not down, the outer eight from `LockBreaks` on. Until its moment a piece has the drift
  of its place 2,000 blocks deeper, so that it gets its meshes and is not drawn. Behind the loading screen no piece is
  named to the renderer, or the screen would wait for them (render/renderer.rs:1802).

### 8.4 The fall

Real physics, guided, for one who is not on the ground, not gliding and not flying. The speed downward is held to 0.8
blocks a tick, to 0.5 in the last 24 blocks. The speed across goes a seventh of the way, each tick, toward what brings
him over the cloth 10 ticks before he lands, 0.8 a tick at most. From everywhere on the stage he comes down within 2
blocks of the middle of the cloth, 298 ticks after `W`, thrown up for the first 38 of them (worked out from 64
places). He can turn and look as he likes. **Who opens his wings flies**, and lands where he likes.

**Landed** is who sits in nothing and stands on a loaded block, or swims with a floor within 3 blocks under him, below
layer 144. A gate, a boat, or his own waterfall in mid air is no landing. The act ends then, or after 1,200 ticks for
one who still flies. Who is still in the air over nothing goes on being held.

At the landing: `Gone`, a save, the music goes on.

**The gift is a state and no moment**, so no quit, crash or detour loses it. It is due while the act is `Gone`, `gift`
is false, the chunks of the cloth are `Full`, no trip waits, and he is within 40 blocks of the cloth. When that has
held for 40 ticks he has it, once in a world: 12,000 points of experience come down on the cloth, and the Dragon Egg
stands on the southern post of the ring round it, (-16, 74, 56), the one post that never bore a light, before the ship
as he sees her. Is that cell taken, it stands in the nearest free one. `gift` is set in the same tick, and a save
begins.

### 8.5 Nobody dies of the edge

The session remembers the last floor on which he stood, swam or was set down.

- **From the stage**, while it stands: that floor lies at layer 144 or higher, his feet are more than 8 blocks under it
  and below layer 150, and he neither glides nor flies. The picture turns white by `(150 - y) / 22`, and at layer 128
  he stands at the arrival. It costs 6 points of health, never the last one, and nothing from `K` on. All rock ends at
  158, so this is one who ran over the edge, or dug a shaft through the island: **a shovel does not open the
  harbour**. Who sits in a boat is set out of it first. With wings one passes. Under layer 40 the same holds for one
  whose wings failed him, or who missed the harbour.
- **In `Falling`**: under layer 40, or under layer 0 for one who glides, white in 10 ticks, and he stands on the cloth,
  unhurt.
- **For everybody else, everywhere, the void is the void as today**, also for one who steps off a quay of the harbour
  while she lives. Who builds under the island stands on his own floor, and nobody takes him from it.

## 9. The harbour

### 9.1 The place

**The program is the plan**: `harbour()` builds it, `harbour_map(x0, x1, z0, z1)` and `section(..)` draw it.
Coordinates from `Harbour::centre()`. The island of today stays cell for cell, with house, square, paths and piers
(checked: 0 cells change).

| what | where | what it says |
|---|---|---|
| **the cloth**, sailcloth in the ground, 19 across, a magenta ring | (-16, 44) | who flew from here came down here |
| **the ship** at the south quay, asleep, her gate open | 84 steps from the cloth | go aboard |
| the harbour office with a lookout, the log | (-46, 26) | he sat here and looked up |
| the waiting hall, benches for 56, one chair out of line | (7, 42) | nobody waits any more |
| the baggage shed, the cloth loft | (34, 38), (42, 8) | never fetched; sails and wings were one cloth |
| three cottages, one for two, one with children, one swept | (-56, -34) | |
| the yard with a small ship that nobody finished | north east mole | they were building when they stopped |
| the low quay, two boats, the third place empty | south east mole | somebody left |
| twelve stones, eleven candles | north west mole | the log tells whose the twelfth is |
| the lighthouse, 48 high, seven flights | south west mole | the one light that nobody can mistake |
| the orchard, three cranes, the bell (5, 75, 61) | | |
| the gate, (20, -44): the exit portal | | the way home; later comers arrive at (20, 73, -37) |
| the old gate, (36, -44) | | the old island |
| a post without a light, south of the cloth | (-16, 56) | something shall stand there one day |

North east and west of the house the ground stays bare, for the City and for him. From the cloth he sees all of the
ship's masts and stern and 89 of 100 parts of her castle; every place is reached on foot (section 19).

**Lots**, the order of the bits of `TownRecord`: 0 to 3 the moles with all that stands on them (light, boats, yard,
stones), 4 cloth, 5 office, 6 hall, 7 baggage shed, 8 loft, 9 to 11 cottages, 12 shed of the yard, 13 and 14 the
cranes of the south quay, 15 bell, 16 orchard, 17 ways and lanterns, which go cell by cell and are never refused.

**The two gates are no lots and are never refused**, since they are ways home and to his old island. Each has three
places on bare ground, tried in this order, and the first one that holds nothing of his is taken and kept in the
record: `GATES` (20, -44), (-20, -44), (40, -20) and `OLD_GATES` (36, -44), (-36, -44), (54, -30), from the middle of
the harbour. He arrives 7 blocks south of the gate, looking south. Is none of the three free, there is no such gate:
then the End Portal goes on leading to (100, 50, 0) after her death where `old_way` is yes, and else to the cloth.

**What waits for her death** (`act == Gone`, or `Falling` for the lamps): the 57 `ShipLamp`s, lit one by one from `W`
+ 75 on; the twelfth candle; the last page of the log; the Dragon Egg (8.4); the cells of the old gate, unless he had
been in the End before. Rods, lanterns and candles burn always. In the open under the stage it is dark: the forlorn
place it shall be.

**No enemy**: the zone of the harbour (`HARBOUR_REACH`, moorings.rs:41) grows from 108 to 116 blocks. House and piers
stay warded; the town is not. He may take it apart.

### 9.2 What lies in it, and the words

| stock (`ShipStock`) | cell (harbour; tower and storey) | contents |
|---|---|---|
| `LoftChest` | (49, 73, 28) | light grey Wool 16, String 12, Elytra with damage 431 |
| `CottageChest` | (-36, 73, -28) | Cookie 8, Apple 3, light blue Carpet 2 |
| `UnclaimedGold` | barrel (58, 73, 40) | Paper 6, Gold Ingot 3, Ender Pearl 2 |
| `UnclaimedBread` | barrel (58, 73, 41) | Bread 4, Saddle 1 |
| `KeeperBarrel` | (-81, 73, 82) | Candle 12, Golden Carrot 2 |
| `HarbourLog` | lectern (-36, 78, 32) | the log, fixed |
| `Tally` | the Archive, storey 8, its lectern | the Tally, fixed |
| `OilLeft`, `OilRight` | the Stack, storey 6, its two chests | Arrow 32 each; they lie in the rubble afterwards (7.3) |
| `Quiver` | the stage, two barrels: (5, 200, 113), (3, 200, 17) | Arrow 32 each, for one who has shot his away |
| `HouseRule` | the Garden and the Stack, storey 11, a lectern each | the rule of the house, fixed |

A container without a stock is empty and gets its slots when it is opened (player/interaction.rs:308). A plain lectern
stays one.

Books: `BookId::HarbourLog` = 4, `HarbourLogEnd` = 5, `TheTally` = 6, `HouseRule` = 7 (3 is that of the Æther); none
is an item.

`the_log.txt`; `the_log_end.txt` is the same with the last page more:

```book
The Log
---
Log of the harbour,
kept by its master.
Wind: none. There is
never any.
---
She flies over us in
the high dark. As long
as four lights burn
she stays up there and
drinks, and the ships
go in and out.

So we feed her.
---
Some went up to keep
the towers. Some to
write, some to sing,
some to plant, and
some to cook for them.
The stairs are long.
They moved in.
---
A ship came in with
nobody aboard. The
table was laid. The
crew had flown ahead,
as crews do. They had
seen four lights and
taken them for ours.
---
So twelve of us flew
up to put them out.
What starves must
sleep, we thought.

I came down alone.
---
I set twelve stones at
the north west corner
and lit eleven.
---
It is not the lights.
It is what they stand
on. Thin as the skin
on milk. I had it
under my boot, and I
did not dare.
---
The city was to stand
round my house. They
have stopped asking
when.
---
I am too old for the
stairs. But falling is
easy here, and the
cloth is always out.
I look up every night.
---
You came down, then,
and it is quiet. Thank
you.

The ship at the quay
asks no fare. I have
gone to light the
twelfth.
```

`the_tally.txt`. It says the two things that he may need, as a house rule. One can win without it:

```book
The Tally
---
First tower, third
hand. Each night, what
she drank from each of
the four.
---
Full. Full. Full.
Full.

She does not tire of
it.
---
The one in the garden
burned low, and she
came down as far as
the trees. We sang
until it was morning,
if it was morning.
---
Rule of the house:
nobody runs on the top
floor, and nobody
drops a hammer there.
A cup fell on the
glass today, and it
rang for an hour.
---
If it should ever go,
do not take the
stairs.
```

`the_house_rule.txt`, on the last floor before the crown of the two near towers. It says plainly what the first drop
has shown, for one who has forgotten it:

```book
The Rule of the House
---
Nobody runs on the
floor above. It is
glass.

Nobody was ever hurt
here by a fall. We are
that high up.
---
Should it break:

not the stairs.

The plank.
```

The last page of `warm_water.txt` (docs/aether_design.md, 5.2, has "Round the house is empty ground") becomes:

```book
Round the house lies
what there is of a
harbour. A city was to
stand here. The ships
still come in for it.
```

### 9.3 Ships and voyage

- **The harbour has a ship of its own**: `GreatShip::of_harbour`, id `HARBOUR_SHIP` = (1 << 20, 64), which no group of
  islands can have; at `quay(East)`, heading East, white, with the same plan, the same stocks, the same loom and
  fruit. She is there from the start.
- **Her site** asks for her hull box alone: `site_boxes` gives it twice, since the box of her pier holds the paving of
  today, which `is_free` (moorings.rs:97) would take for a player's work.
- **She sails out**: `ShipRoute::outward`, 2,400 blocks straight ahead over whatever lies there. 1,250 ticks before
  the end his eyes grow heavy (`SLEEP_BEFORE_END`, gen/ship_route.rs), which leaves him 57 s of open sky, and he wakes
  in the Æther. `dock_ship`, `open_cabin` and `take_new_wings` of its 8.3 work for her as they are; `leave_ships` lets
  her lie at her quay again. So the harbour is where one sets out, and the dream is where one arrives.
- **The ships of the outer islands stay** and do what they do: they sail for the harbour, and who is aboard dreams
  before he sees it.
- **A ship that heads east finds her quay taken.** With nobody aboard, `sail_on` (game/session/sailing.rs:155) holds
  the clock of every ship but the harbour's own at `ticks - SLEEP_BEFORE_END` when her heading is East. She hangs in
  the sky and goes home when nobody sees her (`end_unseen_voyage`). The same holds for one who lies dead aboard, whose
  ship would dock today.
- **A level of today may hold such a ship at the quay already** (`VoyageStage::Docked`). As long as the voyage of the
  level is another ship that heads East and is docked or nearer to her end than `SLEEP_BEFORE_END`, the harbour's own
  ship is neither shown nor open. She is there again when that voyage ends. The owner's save is in this very state,
  but his ship heads South and lies at the west quay, where her hull meets no cell of the town.
- Under the stage every course is as today. Of 480 ways into 120 harbours 33 bring a mast into the rim of the rock, up
  to 16 deep; nobody is awake aboard.

### 9.4 What changes in the Æther

`DimensionHeights::AETHER` for its heights (4.3); the last page of `warm_water.txt`; `knows_the_dream` (11.1);
`drawn_distance` gets the arm of 4.5; `unload_chunk` gives nothing for a chunk of the yard. Its sky and this one's
(10.5) have branches of their own. `Session::veil` asks its sleep first, then the bath, then the white of 8.5, then
the flash.

## 10. Bars, music, sounds, light, the score

**Where he has to be.** Bars, music, mood, motes and pulse follow from the record and from `near_stage()`: he is
within 300 blocks of the middle and from layer 128 up, or the act is `Falling`. Anywhere else in the End there is no
bar, no track, and the sky is `STILL`: his old island 4,000 blocks away stays the quiet place that it is, however long
she lives. The track `Fall` alone goes to its end wherever he is in the End.

### 10.1 The bars

On his screen `gui_scale` is 1, so the bars have a scale of their own: `Game::boss_scale`, that of the HUD and 3 at
least, as `chat_scale` has 2 (game/game.rs:1123). Row `r`: name at `y = 2 + 19 r`, bar at `y = 12 + 19 r`, 182 by 5
units, centred. The target readout moves under them (`target_readout::draw` gets a top margin). Hidden with F1.
Pictures: `gui/sprites/boss_bar/` white, pink, purple, red, background and progress, each with a flat colour for a
pack without it.

```text
PHASE ONE: locked. Steel (white_*), always full, four studs, a padlock in the middle.
                                    Ender Dragon
  +----------+-------------------------+===+-------------------------+----------+
  |##########<*>###########<*>#########|[o]|##########<*>###########<*>########|
  +----------+-------------------------+===+-------------------------+----------+
                                    End Crystal
  [####################################.........................................]    purple; red while it runs down
PHASE TWO: six pieces of magenta (pink_*), 2 units of nothing between them.
  [##########]  [##########]  [##########]  [##########]     .  .            .  .

stud, lit   stud, out   padlock, 9 by 9 from 2 units over the bar      colours
  ..#..       ..#..        ..#####..                                   lit: E83CC8 with a white middle; out: 2A2430
  .#o#.       .#.#.        .##...##.                                   steel: C8CCD4, its edge 50545C
  #ooo#       #...#        .#.....#.                                   gap and edges: 101014
  .#o#.       .#.#.        #########                                   middles of the studs at 23, 68, 114, 159
  ..#..       ..#..        ####o####
                           ####o####
                           #########
                           .#######.
```

- Edges of the six pieces: 0, 30, 61, 91, 121, 152, 182, each 1 shorter at both ends.
- An arrow rings on her: the bar jumps up by 1 unit and is lit for 3 ticks. A piece that is lost turns white and falls
  1 unit a tick for 8. With each beat of the heart the pieces are lit for 2 ticks. In the last 100 ticks of its clock
  a crystal's bar trembles by 1.
- **Which crystal**: the one whose clock has least left; else the one that falls; else that of the tower he is in or
  within 12 blocks of; else none. Before its glass breaks the bar is full, and it stays full until the strike on the
  floor.
- **The arm**: during a pass `HudState::arm` holds the rest of his arm from 0 to 1 (6.6). `attack_indicator` draws the
  smaller of it and its own share.
- Her bar fills from tick 60 to 100 of her coming; the padlock snaps shut at 104. It stays, empty, until `W` or tick
  14 by hand.
- `filled` is whole units and `flash` whole ticks: the HUD is painted anew only when one changes.

### 10.2 The music

A thread of its own decodes the file with the calls that `decode_within` uses (audio/step_pack.rs:217) into a ring of
65,536 stereo frames (0.5 MB); `MusicSource`, a `rodio::Source` as `VoiceSource` is, reads it with linear
interpolation, so rate and pitch cost nothing, and level and pitch glide. A track that goes round is mixed over its
own beginning for half a second. A dry ring: silence, a glide back, one line on standard error. A missing file: told
once, silent. It goes on in a pause (L6332), begins at once and replaces what plays (L6321). `SoundGroup::Music`, key
`music`, after `Master`: the slider and the options follow from `SoundGroup::ALL`. When the slider is let go and no
music plays, four seconds of `Fight` are heard.

| `MusicTrack` | event | length | loudness | factor | pitch | goes round |
|---|---|---|---|---|---|---|
| `Fight` | `music.dragon` | 344.15 s | -45.0 LUFS | 18.0 | 1.000 | yes |
| `Anger` | `music.dragon` | 344.15 s | -45.0 LUFS | 22.0 | 1.122 | yes |
| `Fall` | our own `clair_de_lune.ogg` (R705) | 313.16 s | -19.6 LUFS | 1.0 | 1.000 | no |

**The boss track of his folder is almost silent** (measured), so each gets the factor that brings it to -20 LUFS; and
it has no beat, so the pulse comes from the game: the clock of a crystal, the beat of her heart.

| state | music | how |
|---|---|---|
| from tick 40 of her coming, phase one | `Fight` | in 1.5 s |
| he is in a tower; the clock of a crystal runs | level 0.6; 0.35 | in 2 s, back in 4 s |
| the lock breaks | none | in 0.5 s |
| phase two | `Anger`, from its beginning; with two hearts pitch 1.189, with one 1.260 | in 1 s; 2 s |
| from `K` on | none. The silence is the effect | 0.1 s |
| `W` + 80, to its end | `Fall` (R705: after the noise, since it begins softly) | in 0.1 s |
| he is dead | level 0.35 | 2 s |

### 10.3 The sounds

18 new rows of `Sound` (after the last there is; the last of them R702), all by the events of his table. The play volume
sets how far one carries.

| `Sound` | event | volume, reach | used for |
|---|---|---|---|
| `DragonGrowl` | `entity.ender_dragon.growl` | 16, 256 | her voice; at 0.72 her cry |
| `DragonFlap` | `entity.ender_dragon.flap` | 8, 128 | each beat of the wings |
| `DragonHurt` | `entity.ender_dragon.hurt` | 8, 128 | an arrow in the heart |
| `DragonShoot` | `entity.ender_dragon.shoot` | 10, 160 | a fireball |
| `DragonRush` | `entity.phantom.swoop` | 12, 134 | a pass: a breath at once, the rush 69 ticks later |
| `DragonHeart` | `entity.warden.heartbeat` | 8, 128 | the pulse of phase two |
| `DragonEnds` | `entity.ender_dragon.death` | 7, 112 | the roar of the explosion, 12 s |
| `GlassyRing` | `block.amethyst_cluster.break` | 10, 128 | no harm done; a crystal lands |
| `HeartStruck` | `entity.player.attack.crit` | 1, 16 | the blow by hand |
| `CrystalLament` | `block.conduit.deactivate` | 12, 134 | THE SOUND OF TRAGEDY, a tone that sinks for 4 s |
| `CrystalLands` | `item.mace.smash_ground_heavy` | 10, 160 | it strikes the obsidian |
| `CrystalDread` | `entity.enderman.stare` | 12, 192 | THE SCARY SOUND; at 1.291 it swells for exactly the 224 ticks |
| `CrystalTick` | `block.note_block.bell` | 12, 192 | the clock |
| `CrystalCharge` | `entity.warden.sonic_charge` | 8, 128 | the last 33 ticks, also hers |
| `GreatBlast` | `entity.warden.sonic_boom` | 12, 192 | a crystal, she herself |
| `StoneBreaks` | `entity.lightning_bolt.thunder` | 6, 96 | towers and island |
| `EndermanScreams` | `entity.enderman.scream` | 4, 64 | the flight |
| `WellBursts` | `entity.breeze.wind_burst` | 8, 128 | the wave out of the well; the ring of a blast as it passes |

- Dread, ticks and the blast of a crystal come from `Toward(the floor, 40)`: from below and never fainter than from 40
  blocks, or nobody at the top is told to leave. The wreck is heard from 45 blocks, wherever he is. A clock that is
  loaded with less left plays the dread at `14.46 / seconds left`, 2 at most.
- Her sounds follow her: `EntityId::DRAGON` is `u32::MAX`, which the store never gives out, and `voice_of`
  (game/session/hearing.rs:70) answers for it with her head between the ticks.
- Sliders: hers and the Endermen's "Hostile Mobs"; glass, crystals and stone "Blocks". The test that compares groups
  with the table gets the exceptions `CrystalLands`, `CrystalTick`, `GreatBlast`, `StoneBreaks`.
- They are decoded when he comes into the End while she lives (`Audio::ready_fight`): 145 s in 43 files, 25.6 MB.
  `DeviceOutput::open_default` (audio/device_output.rs:130) decodes every member of `Sound::ALL` when the game starts;
  it leaves out those for which `Sound::is_of_fight` says yes, or nobody would be spared them.

### 10.4 Light, dust, flash, shake

- **`GlowBatch`**: triangles with a colour at each corner; black adds nothing, which is the soft edge. A third
  pipeline beside `triangles` and `lines` of `GpuFlat`, blend one plus one, depth tested and not written, drawn after
  the translucent sections and before the lines (render/gpu_world.rs, in the pass of `target.resume`), without the fog
  of its slot: the fog is worked out at each corner, for two thirds of the way, so lights outlast the land by half.
  The way without a GPU adds after `fog.apply` and the clouds.
- **Beams**: from each crystal that is left to her breast, two ribbons that face the eye: C22CA0 at 0.5, inside it
  FFE0F8. Half width 0.25 blocks or 0.004 of the distance. Pulses run to her at 2 blocks a tick, 16 apart; her halo
  swells when one arrives. A beam that breaks runs up to her in 10 ticks.
- **Halos**, discs of 12 triangles: each eye D243F4, 0.6 blocks; the heart closed E83CC8 at 0.15, 1.5; the heart OPEN
  FF5AD8 at 1.0 and white at 0.4, 2.0 blocks **or 0.035 of the distance**, 32 pixels on his screen however far she is;
  her wounds while she cries (`glow`), E83CC8 along the seams of the breast and on both webs, 1.5 blocks each;
  a crystal D07CFF at 0.6, 3.0 or 0.03; on its clock from D07CFF to FF3020, 2 to 6 blocks, swelling with each tick; a
  fireball B050E0, 1.2, with eight smaller ones behind it.
- **Bursts** `{ place, kind, born, seed }`: where stone `i` is after `t` ticks is a formula (thrown, gravity
  `pull(0.08)`, drag 0.98). Nothing is stored or collided. At most 24 at once, 1,200 stones a frame.

| kind | stones | drawn as | throw | life |
|---|---|---|---|---|
| `Rubble(block)` | 160 | squares of the block's tile, 0.15 to 0.5, turning | 0.3 to 1.1 | 60 |
| `Dust` | 40 | halos of 1.5 to 4 blocks, 3A3440, growing | 0.05 to 0.3 | 80 |
| `Embers` | 60 | halos of 0.15 to 0.4, FF60D0 to FFB040 | 0.4 to 1.6 | 50 |
| `Shards` | 80 | small bright triangles, E0A0FF | 0.2 to 0.9 | 50 |
| `Sparks` | 140 | streaks as long as their way in a tick, FFF2FF to FF9AE8, nearly level | 1.0 to 7.5 | 26 |

- **Motes**: one in each cell of 6 blocks within 18 of the eye, at a place that a hash of the cell gives, drawn as a
  streak of half a tick's way. They tell him that he falls. Light 0.3 in the fight, 1.0 in the fall, 0.1 at the
  harbour.
- **Flash** (`veil`): rises in one tick, falls evenly. Never over 0.85, never two within 20 ticks, no light pulses
  faster than 2.5 times a second.
- **Shake**: a number from 0 to 1 that falls by 1/30 a tick, `q` its square: roll `2.2 q sin(2 pi 7.3 t)` degrees, eye
  up `0.06 q sin(2 pi 9.1 t)`, eye aside `0.04 q sin(2 pi 6.1 t)`, all times the slider Damage Tilt, in the first
  person. **It never turns the look: the crosshair stays true.**

### 10.5 The sky

`EndMood`: strength and tint of the sky's picture, factor and colour of the light, colour of the fog, in the branch of
`end_sky` of `draw_world` (render/renderer.rs:663). The sky's uniform gets one row, the tint; `end_colour` multiplies
by it in sky.wgsl and `SkyArt::end_colour`. **`STILL` is today's picture, texel for texel.** An explosion lights the
land by raising the light of the sky.

| mood | sky | tint | light | its colour | fog | when |
|---|---|---|---|---|---|---|
| `STILL` | 0.16 | 1, 1, 1 | 0.20 | C8D2C4 | 0C0614 | today; the harbour; the ships |
| `HERS` | 0.20 | 1, 0.85, 1.05 | 0.20 | C6B8DA | 10061C | phase one |
| `BLEEDING` | 0.26 | 1.1, 0.6, 0.85 | 0.17 | D8A0C4 | 1C0618 | a quarter of the way for each fallen tower |
| `ANGER` | 0.32 | 1.2, 0.45, 0.7 | 0.15 | F088B8 | 280814 | phase two; each beat +0.02 light for 3 ticks |
| `HUSH` | 0.05 | 1, 0.9, 1 | 0.07 | B0A0C0 | 06030A | the last ascent; before the smile |
| `WHITE` | 0.60 | 1, 1, 1 | 1.00 | FFF4FF | 584858 | one tick, the explosion |
| `EMBER` | 0.12 | 1.2, 0.6, 0.4 | 0.45 | FFB080 | 301410 | after it, while the island breaks |
| `CLEAR` | 0.34 | 0.85, 0.95, 1.15 | 0.24 | C8D4F0 | 0A0A1C | the fall: the stars come out |

### 10.6 The score

`(tick, act)`, pitches in brackets. A row is played only when the tick before it was the last one of its clock, as
`follows` has it (game/session/ship_scene.rs:360), so a load or a command plays nothing twice. Mood, bars and music
are worked out anew each tick.

**She comes** (clock of `Coming`)

| tick | light and picture | sound |
|---|---|---|
| 0 | `HERS` in 80 ticks | |
| 20 | | growl (0.8) from 180 blocks in the north, high up |
| 40, 50, 60, 70 | the four beams light | the music; flaps from now on |
| 60 | the first Endermen turn and run; her bar fills | 4 screams (0.9 to 1.1), then one with each leap |
| 104 | the padlock shuts | `MooringParts` (0.7) |
| 168 | shake 0.3 as she passes over the middle | growl (1.0) |

**A crystal** (its clock)

- **0**: `Shards`; the beam runs up; the bar shakes. *Heard*: the glass (`play_block`); the lament (0.9); at 9 the
  lament (1.35) and her growl (1.2)
- **Struck before that**, by hand or from afar: `GlassyRing` (1.2), its halo doubled for 5 ticks, then a halo in each
  of the 25 panes for 5
- **0 to 76**: its halo falls along
- **76**: `Embers`, `Dust`; shake 0.4; the bar turns red. *Heard*: `CrystalLands` (1.0), `GlassyRing` (0.7), the dread
  (1.291)
- **76 + 0, 22, 42, 60, 76 ..**: 19 ticks, the next after `max(8, round(left / 10))`: halo and bar are lit, a ring
  of light runs out along the ground and dies at 40 blocks, and **a second one climbs the well** to the crown in 20
  ticks: height is no shelter. *Heard*: `CrystalTick`, 0.8 rising to 1.4
- **175**: *Heard*: the charge (1.3), 25 ticks long
- **180**: the wave sets out, a glow comes up out of the well; shake 0.25, at 190 0.4
- **200**: the wave runs over gallery and rim, two rings to 26 blocks in 10 ticks; its column shoots 40 blocks up and
  goes out in 12; `Shards`, `Dust` out of the crown; shake 0.8. *Heard*: `WellBursts` (0.7)
- **267**: the halo shrinks to a point. *Heard*: the charge (1.0)
- **300**: flash FFFFFF 0.85 for 6 ticks within 40 blocks, 0 at 160; the blaze behind the tower, 30 ticks; the land
  0.4 lighter with it; **the ring** (24.2); shake 1.0; `Rubble`, `Embers`, `Sparks`, and `Embers` out of the crown.
  *Heard*: `GreatBlast` (1.0) and nothing beside it
- **as the ring passes him**, wherever he is: shake 0.7 at the tower, half of it at 60 blocks. *Heard*: `WellBursts`
  (0.9) from the side of the tower
- **306**: `Dust`. *Heard*: `StoneBreaks` (0.7)
- **each blow**: `Rubble`, `Dust`, shake 0.5. *Heard*: growl (0.9), `StoneBreaks` (0.6 to 0.9)
- **`Down`**: a stud goes out. *Heard*: `MooringParts` (1.0)

**The lock breaks** (clock of `LockBreaks`): 0 `ANGER` in 60 ticks; 10, 16, 22 three chains (1.0, 1.1, 0.8), the
padlock falls; 30 the steel cracks into six pieces; 40 growl (0.7), her breast opens and the heart lights for 40 ticks
while she hangs over the middle; 60 the first beat.

**A pass**: the rush 69 ticks before she is there, or `69 / ticks` as its pitch; the roar, a growl (1.1), at 30
before. The heart beats every 22 ticks with six parts left, then 20, 18, 15, 12, 10. An arrow in the heart:
`DragonHurt` (1.0), growl (1.2), `Embers`, a piece of the bar, shake 0.15. A brush: shake 0.8. A tired arm on the
heart: `GlassyRing` (0.8), `Shards`. A fireball bursts: `Explode` (1.2), `Embers`, shake 0.35 within 12 blocks.

**By arrows** (clock of `ByArrows`)

| tick | light and picture | sound |
|---|---|---|
| 0 | flash FF5AD8 0.35, 8 ticks; heart white; shake 0.3; the last piece falls | hurt (0.8) |
| 8, 30, 66, 110 | `Embers` every 6 ticks until 150 | beats (0.9, 0.8, 0.7, 0.6), slower and slower |
| 14 | `HUSH` in 80 ticks | growl (1.3) |
| 24, 40, 58, 80, 106, 134 | the heart is a lamp that one follows upward | flaps (0.9 falling to 0.7) |
| 150 | the heart alone still burns; her head turns down to him | **nothing for 12 ticks** |
| 162 | `glow` to 1 in 6 ticks; the heart flares, its halo 8 blocks wide | **the cry**: growl (0.72), at 164 (1.35) |
| 182 | | the rush (1.0), which comes with her |
| 217 | `glow` and heart go out in 10 ticks; a streak of `Embers` behind her | |

**By hand** (clock of `ByHand`)

| tick | light and picture | sound |
|---|---|---|
| 0 | flash FF5AD8 0.35; shake 0.8; all pieces burst | `HeartStruck` (1.0), hurt (0.7) |
| 8 to 34 | `Dust` and `Rubble` along her plough | |
| 14 | the bar is gone; `HUSH` from 20 on in 60 | growl (1.3) |
| 34, 58, 84 | the heart shows her way | beats (0.9, 0.8, 0.7) |
| 96 | the halo trembles until 150 | **the cry**: growl (0.72) |
| 180 | | **silence** |
| 190 | the smile; a halo of 5 blocks behind her head | one beat (0.6), the last |
| 214 | the halo grows from 5 to 9 | the charge (1.0) |

If the clock has waited for 20 ticks she growls once, softly, from where she lies.

**The wreck** (clock of `Falling`)

- **0**: flash FFFFFF 0.85, 24 ticks; `WHITE` one tick, `EMBER` in 30; shake 1.0; `Embers`, `Rubble`, `Shards`; a halo
  of 60 blocks for 200 ticks. *Heard*: `GreatBlast` (0.8), `Explode` (0.7)
- **4**: the ring; `Rubble` and `Dust` on it every 5 ticks, where it is nearest to him, until 60. *Heard*:
  `DragonEnds` (1.0)
- **80**: *Heard*: `Fall` begins (R705; it was 10)
- **18, 40, 60, 94**: shake 0.5; from 60 on motes 1.0, `CLEAR` in 120. *Heard*: stone (0.7), stone (0.8), `Explode`
  (0.6), stone (0.5)

**The fall**, by the ticks that are left: 120 the beam of the lighthouse turns, once in 6 s; 60 **the bell, once**; 40
the wind sinks to 0.1. The wind follows his speed, 0.6 at most. **After the landing**: `Dust`; at 20 one stone falls
into the void beside the island; at 100 `STILL` in 300 ticks, motes 0.1. The gift comes by its own rule (8.4). Not a
word is written.

The mix was worked out with the real clips: never more than 6 voices, no peak over 0.95 by arrows, 1.17 for a tenth of
a second by hand.

## 11. Saves, death, commands, his world

### 11.1 The record

`LevelData::dragon: DragonRecord` behind the tag **0xCC** (0xCB is the world type of R665), after the dream of the Æther (0xCA) and before the
stronghold record, which stays last (save/level_data.rs:158). Written only when it is not untouched. In order: form
`u8` = 1; act `u8`; clock `u32`; four times stage `u8`, clock `u32`, struck `u8`; hearts `u8`; old way `u8` (0 not
asked, 1 no, 2 yes); knew the house `bool`; count `u32` and for each chunk two `i32` and a `u16`; count `u32` and for
each chunk of the town two `i32`; open `u32`; shut `u32`; the places of the two gates `u8`, `u8`; gift `bool`. Some 5
KB at the most.

**How the acts follow** (`DragonRecord::tick`, once a tick, not behind the loading screen):

| act | its clock runs | goes over |
|---|---|---|
| `Unmet` | none | when he is on the stage and `left_platform` (14.1): `Coming` |
| `Coming` | while he is on the stage | at 282: `Circling` |
| `Circling` | none | when all four towers are `Down`: `LockBreaks` |
| `LockBreaks` | while he is on the stage | at 80: `Angry` |
| `Angry` | none | the sixth arrow: `ByArrows`. One blow: `ByHand` |
| `ByArrows` | while he is alive and on the stage | at 250: `Falling` |
| `ByHand` | the same, and stands at 186 while `sees_her` is false | at 247: `Falling` |
| `Falling` | always | when he has landed, or at 1,200: `Gone` |

A tower: `Whole`, `break_glass` (up to `Circling`), `Broken` with its clock, at 300 `Torn` with the clock at 0,
`strike_tower(k, side)` sets a bit and the clocks of all torn ones to 0, with six bits `Down`. A torn one whose clock
reads 900 is `Down`. Its clock runs wherever he is in the End. In `LockBreaks` one arrow may strike the open heart. An
arrow that arrives while he is dead counts nowhere. `on_stage` is false for a dead man and a spectator, and nothing of
all this moves behind the loading screen or while an `Arrival` waits.

- **`leave`** (he leaves the End, by whatever way): `Coming` becomes `Unmet`; a tower that is `Broken` or `Torn` is
  `Down`: the blast came while he was away; the clock of `LockBreaks` begins anew. **`ByArrows` and `ByHand` stay**,
  with the clock at 0 and at 44: she is mortally struck, and her end waits for him, for it is there once in a world.
  Only `Falling` becomes `Gone`.
- **`opened`** (after a load, and at each entry): a crystal that was still falling lies on the floor with its full 224
  ticks; a clock of 300 to 475 is one of a build before R703 and keeps the ticks that were left to it; `ByArrows` stands
  at 0, with her 45 layers over the middle (24.1); `ByHand` stands at 44, in which she comes to him from 24 blocks before his
  look.
- `old_way` and `knew_house` are asked once, by the first `open_story` in the End: the chunk (6, 0) in the save;
  `house_stands()`. **`knows_the_dream`** of the Æther becomes: `dreams > 0`, or `knew_house` once it was asked, or
  `house_stands()` before that.

Checked by a random walk over this very table: 3,000 stories with leavings, quits and deaths. No act goes back but
`Coming` by a leaving, no tower rises, no heart comes back, phase two never begins with a tower that stands, no end is
skipped, and each of them is won. Without a dragon at all it reaches phase two by itself.

### 11.2 What is written when

1. Saves begin at the arrival (after `Landing::Stage`, `Quay`), at each `Down`, at `K` and at the landing. The
   autosave stands still from `K` to the landing. A pause and the last save write as always.
2. The last save of a session does all the work on the stones that is left (`settle_stones` in `settle_for_good`,
   game/session/saving.rs:161), 0.2 s at most: no world opens with half an island.
3. Files go in the order chunks, level, player. **Chunks newer than the level**: raising writes over air alone and
   compares first; a blast that finds a ruin changes nothing, since a cell changes only where it holds the kind that
   the plan had. **`Gone`, and he still up there**: `open_story` finds him over the harbour from layer 144 up, not
   gliding, and he stands on the cloth.
4. **A chunk that was damaged** is set aside and made anew (`refuse`, `request`; R54), while its patch still says
   raised. So `agree_new` trusts the blocks: is such a chunk bare from section 9 up while the stage stands, the patch
   is forgotten and the lid goes on.

### 11.3 Every state

| state | he quits and comes back | he dies | he leaves and returns |
|---|---|---|---|
| Coming | goes on at its tick, without the Endermen | the same | she comes anew |
| Circling | she is on her ring, fallen towers lie | the same | the same |
| a crystal ticks | with the ticks that were left; dread and bar go on | it ticks on | a ruin |
| a ruin | she goes on with the next blow | the same | a ruin that lies still |
| the lock breaks | goes on | begins as he wakes | begins anew |
| Angry | hearts stay, she gathers for a pass | the same | the same |
| by arrows, by hand | from the first tick; from 44 | `/kill`: her end waits, and begins anew as after a load | by a command: her end waits |
| Falling | hangs where he was until the land is there, then falls on | `/kill`: `Gone`, as he leaves | the harbour |
| Gone | | as in all the End | the harbour, for good |

**Who dies on the stage wakes on the arrival stone**, as long as she lives (any act before `Falling`; his body lay
where `StagePlan::holds` says yes). His things lie where he fell, for the five minutes that things lie anywhere. His
bed, his anchor and the homes of the Æther stay as they are. Without this rule each death in phase two would cost the
whole way back from his bed through a stronghold: `Player::respawn` (player/player.rs:894) knows only bed, anchor and
world spawn, an anchor in the End blows up (R539), and on the stage stands no bed. `Session::respawn` asks
`wakes_on_stage()` first. It uses `Player::revive`, the part of `respawn` before the place is looked for, so that the
two cannot drift apart. With wings, a ship or an old gate he goes elsewhere to die, and there the rule of today holds.

**Peaceful**: she comes, circles, does not shoot; the straight hit throws and does not kill; blows hurt by the
difficulty, that is not at all; the blast of a crystal hurts as ever, since it knows no difficulty (24.2). The fight can
be won. **Creative**: she shoots and passes; nothing hurts; a straight hit throws. **Spectator**: he is not there for
her. **Totem**: it saves from the straight hit, and he is thrown.

### 11.4 Commands

`Command::Dragon(DragonOp)`, parsed as `ship` is (game/command.rs:852), for game masters; fail outside of the End but
for `status`.

Unit D5, the story:

- `dragon status`: act, clock, towers, hearts, old way; chunks raised, razed, mixed; the middle
- `dragon stage`, `dragon harbour`: takes him to the arrival, to the cloth; changes nothing
- `dragon reset`: the story from the beginning and the stage raised anew, also with a changed plan. He stands at the
  arrival behind the loading screen; every raised chunk gets the mark "raze, then raise" (`StonePatch` bit 10), the
  323 chunks are unloaded and read again, and `agree` empties sections 9 to 19 before the lid goes on. Containers
  spill at the arrival. Only a chunk that was mixed before keeps what is not the plan's. Without the first step the
  rubble of the ruins would count as his work and hang in the sky after the next wreck. Old way, town and gift stay
- `dragon come`: `Coming` 0. `dragon phase one`: `Circling`. `dragon phase two`: all towers `Down` with their stones,
  `LockBreaks` 0
- `dragon tower <1-4> <glass|land|push|blast|down>`: as if he had broken its glass; the strike on the floor now; three
  seconds before the wave that pushes him off (R702); three
  seconds before the blast; the ruin at once
- `dragon heart <0-5>`: phase two with so many arrows in her; after 5 the next one ends it
- `dragon end <arrows|hand>`: the last hit, now. `dragon wreck`: the tick `W`. `dragon gone`: the end of it all
  without the show

Units D2, D6, D7, D8, to look at, to practise, to tune:

- D2: `dragon pose <glide|up|down|dive|lie|cry|smile|off>`: shows her without a fight, 50 blocks before him; `lie`,
  `cry` and `smile` before his eyes, where he looked when he typed it
- D6: `dragon pass [aside]`: a pass from where he looks, or 4 blocks beside him, to practise the blow. `dragon
  fireball`: one ball. `dragon shades`: the Endermen again
- D7: `dragon bar <locked 0-4|hearts 0-6|clock ticks|off>`, `dragon mood <name>`, `dragon burst
  <rubble|dust|embers|shards|sparks>`
- D8: `dragon music <fight|anger|fall|off>`, `dragon score <coming|crystal|arrows|hand|wreck> [tick]`: the rows alone,
  without a dragon

### 11.5 The owner's world

New World (13): the harbour at (-1857, 72, 3521), so the middle of the stage at (-1856, 200, 3520). All 289 chunks
round it are saved with 16 sections; none holds a block above layer 95 or of a kind that the plan does not have (read,
not changed, by the author of world.md).

1. **It opens in the Overworld or the Nether**: nothing happens. The level has no tag 0xCC. **From the first visit to
   the End on the world is closed to older builds.** When the tag is written for the first time the level is written
   twice, as the Æther does with the player (its 9.1), so that `level.dat_old` has it too. Or an older build would
   quietly fall back to that file, play on without the dragon, and she would live again here afterwards.
2. **It opens in the End, or he goes there**: the old way is found open and kept; that he knew the house too. The chat
   says once, in such a world only: "Something has come to live in the sky over the harbour." His chunks grow as they
   are read. Near his old island nothing changes.
3. **At the harbour, by ship or wing**: the stage is put over it chunk by chunk before it is drawn. He sees an island
   in the sky and his harbour in its shadow. House, bath, chests, piers, ships: untouched. If he stands in the air
   where rock will be, he is set down at the arrival.
4. **Aboard a ship that lies at a quay** (his present state): nothing moves. Only when she heads East is the harbour's
   own ship kept away until that voyage ends (9.3).
5. **The town comes**, lot by lot: a lot is looked through as soon as all its chunks are `Full`. Holds it anything
   that neither the generator nor `HarbourPlan` put there, it stays empty for good. Only air and End Stone give way
   (as in `lay_harbour`, game/session/harbour.rs:145).
6. **He goes through his End Portal**: the stage, and behind the stump, on the ground, the old gate and the gate to the
   harbour beside the exit. The chat, once: "The old ways still open, behind you." A drop and a dozen steps, and he
   stands at (100, 50, 0) as ever, with his causeway, his island, his ships, his bridges, or before the gate of the
   harbour, where his house and his chests are. That third gate is there because with the Æther no ship ends at the
   harbour any more.
7. **Something of his where rock should be**: never written over. The chunk is marked mixed, and at the end only
   stones of the plan go.
8. **A voyage under way goes on** and ends in the Æther.
9. **After the fight** both ways stand at the harbour.

So nothing that he can reach today is locked away at any moment, and no block of his is written over or removed.
`dragon reset` brings a changed plan into it, as `ship rebuild` does. The lead makes a copy of it first
(`SaveLayout::backup_world`).

## 12. All numbers

Ticks are twentieths of a second, speeds blocks a tick, harm in points (two to a heart). One constant each, with the
unit that uses it.

| what | value | what | value |
|---|---|---|---|
| **the End** layers, gravity, sight | 320, 0.8, 16 chunks | **the island** ground, reach, lowest | 199, 145, 158 |
| **towers** apart, from the middle, layers | 128, 90, 120 | glass, crystal's top | 315, 319 |
| **her** `GROWN` (`mobs/dragon_frame.rs`) | 2.5 | long, across, head | 70, 65, 8.2 |
| rings: out, over the ground | 34, 70 and 150, 88 | cruise | 1.2 |
| turn at most, phase one, a pass | 4, 6 degrees | bank at most | 55 degrees |
| keeps from him, outside, at a window | 50, 34 | wind of her wings within, pause, throw | 34, 40, (1.4, 0.6) |
| **coming** in all, down | 282, 168 | he has stood, at most | 200 |
| **fireball** speed | 1.8 | at once, 0 to 3 glasses broken | 2, 3, 4, 5 |
| pause by glasses broken | 45 to 75, 40 to 65, 35 to 55, 30 to 45 | silent before a blast | 100 |
| direct; burst; radius | 6; 6 to 0; 4 | embers: radius, ticks, harm | 3, 100, 2 every 20 |
| grace when he steps out; jaw before | 60; 12 | power against blocks, phase two only | 2.5 |
| **arrival** over the ground | 8 | bays: middle, radius | (-52, 116), (52, 116), 28 |
| **Endermen** number, speed, startled at | 24, 0.42, 60 | over the edge at | 95 to 263 |
| **crystal** falls, clock, blast at | 76, 224, 300 | blast | 10 to 37 blocks, 0 at 40; leaves 1 |
| wave climbs, pushes at | 180, 200 | he is thrown up; to | 0.8; 27 blocks from the middle |
| he is on the ground at | 272 to 291 | from the edge of the island | 14 at the least |
| ring and harm run at | 7 a tick | flash, blaze | 6, 30 ticks |
| nothing beyond | 40 | push; falls on him | 2 (1 - d / 40); 6 |
| in the box of the tower `d` is at most | 20 | thrown out of it | (1.6, 0.6) |
| an arrow breaks the glass from `h` | 100 | struck, it swings by, for | 8 degrees, 20 |
| **ruin** first blow, apart, circle | 60 (to 140), 30, 40 | falls by itself after | 900 |
| blow: harm, within, throw | 8, 9, (1.4, 0.6) | falling stone | 3, within 16, every 20 |
| **lock** breaks for | 80 | the heart shows | 40 to 80 |
| **pass** speed on the line, first to last | 1.55 to 2.20 | from pass to pass | 11 to 16 s |
| on the way in at most | 1.7 of it | way laid anew every | 10 |
| plates open, line fixed, shut | -64, -40, +10 | heart over his feet | 3.8 |
| the line has | 32 to 50 | nearest ruin; turn at most | 8; 6 degrees |
| lead of her aim | 0.5 | throw kept from the edge, a gate | 10, 6 |
| straight hit | 3.1 | brush | 7.2: 4, (2.4, 1.1) |
| gust | 11.4: 0.5 | shield | no harm, half the throw |
| **arrow** ball of the heart | 2.2 | parts; each pass | 6; one |
| swerves when struck before | 8 | faster with each part | 0.13 |
| **blow** reach, ball, lives | 3.0, 3.0, its tick and 1 | arm at rest before, else a brush | 10 |
| **by arrows** tumble, ascent, hang, fall | 24, 126, 67, 33 | hangs over the middle at | 81 |
| **by hand** in all; waits at, at most | 247; 186, 100 | snout before his eye | 2.6 |
| he is thrown, off her way by | (2.6, 1.0), 100 degrees | she ploughs on | 34 blocks |
| her head follows him | 4 degrees a tick, to 60 | he sees her within, for | 30 degrees, 5 ticks |
| growls; drags herself after him, once | 20; 40 | beyond | 12 blocks |
| **wreck** thrown up | 3.6 | ring | 2.4 |
| razing in a tick | 4 ms | light evens out | from 75, 5 chunks a tick |
| pieces let go, end | 62, 282 | a top is lifted, let go, gone | 300, 306, 366 |
| stones of a tower in a tick | 500 | lamps lit again | one a tick from 75 on |
| **fall** down at most, last 24 blocks | 0.8, 0.5 | across at most | 0.8 |
| **caught** white from, set at; costs | 150, 128; 6, never the last | in `Falling`, under | layer 40, 0 on wings |
| 8 blocks under his last floor | from layer 144 up | the act ends after | 1,200 |
| **the harbour's ship** sails | 2,400 blocks | eyes heavy before the end | 1,250 |
| **gift** | 12,000 points, the Dragon Egg | within, held for | 40 blocks, 40 |

Kinds of harm: fireball `Explosion`, embers and the blast of a crystal `Magic`, brush and blows at a ruin `MobAttack`
credited to `EntityId::DRAGON` with her place, falling stone and crystal `FallingBlock`, the straight hit `Rammed`. All
but the last and the blast go by difficulty and armour as the table of kinds says.

**The blast**, in points, by distance, whatever the difficulty and whatever he wears:

| distance | up to 37 | 38 | 39 | 40 |
|---|---|---|---|---|
| points | 10 | 6.7 | 3.3 | 0 |
| with Resistance I, II | 8, 6 | 5.3, 4 | 2.7, 2 | 0 |

**Can a bow, iron and no wings do it?** In a model whose hands are guessed (dragon.md, 11): a sure hand needs 6 to 7
passes, a fair one 8, an unsure one 14, with under 0.2 deaths on average. Twice that would not surprise. The blow by
hand works for a practised hand in 63 to 96 of 100 tries, for an unsure one in 23 to 48. The model had a man who
stands or steps aside; since the line is flown at her true speed to one who runs as well (6.3), its times hold for
him. The whole fight takes some 10 to 12 minutes without a death, 7 of them the towers (the climb is an estimate). Who
has everything saves the climb; the heart is as hard for him as for anybody.

**The first knobs**, if he finds it: too deadly, `ROARS` (40) and the ball of 3.1; too long, the pause between passes;
the blow too hard, `LIVE` from 1 to 2 gives 50 ms more; the climbs too long, an arrow counts from the hall on (`h` 5 in
place of 100), which spares 7 of 12 storeys; she looks small, or too large, `DragonFrame::GROWN`, after which the
programs of 24.1 have to be run again.

## 13. What it costs

The limits: 60 frames a second at 32 chunks, ticks under 25 ms. A tick at 32 chunks takes some 14 ms in flight (R584).
All figures are estimates or worked out; what is to be measured says so.

- **The first loading of the stage** (measured at the join): 20 ms a tick behind the screen; `lid` 0.35 ms for each of
  248 chunks, 0.9 for one with a tower; 574 sections more to mesh.
- **She, crystals, beams, bursts**: a tick below 0.1 ms, but 0.5 ms for the choice of a way, once in 14 s, and 0.05 to
  0.25 for laying it anew, every tenth tick (1 to 13 tries of some 100 places each); a frame 0.5 ms at the most, all
  together.
- **The blast of a tower** (measured at the join): one tick of 0.5 ms to lift 20 sections, one of 1.5 to empty four
  chunks, 7 ticks of 0.8 ms for 500 blocks and at most 3 ms of light, which has its limit; 20 sections are meshed for
  the copy within 6 ticks, some 14 a few times, within the 64 that a frame may ask for. **A blow**: 1.2 ms, once in 30
  ticks.
- **The yard**: 1,150 chunks from `LockBreaks` on, and 16 empty ones for each tower that stands, nearly all empty, in
  the budget of the land and last in its order; a frame 0.3 ms for eight layers.
- **The razing** (measured at the join): 4.2 ms at most in each of 71 ticks; frames nothing, since a section of air
  needs no mesh. **The light after it**: 1.3 ms in 70 ticks, and 4 meshes a frame.
- **The town in an old world**: one chunk a tick, 4 ms for one of a mole.
- **The bars** (measured at the join): when one changes the HUD is painted anew, 1 to 3 ms, 9 times a second while a
  clock runs.
- **Music**: nothing for tick and frame; its thread below 1 percent of a core.
- **Memory**: 25 MB of clips and 0.5 MB of ring while he is in the End; 25 MB of faces of the pieces on the card, for
  a minute.

Without a GPU (`--cpu`) she is slow while she is in view. That way is the reference and no way to play.

## 14. Contracts

A type or function belongs to the unit named. Nobody changes a signature of this section. Who needs what another unit
makes writes it into his copy as it stands here, in the file named here, with a body that is just enough for his tests
(**a stand-in**), and lists it in his report; at the join the owner's file is taken whole. **Unit D1 is written and
joined before all others begin**: it lays every hook into the shared files, with empty bodies in files that belong to
one later unit each. So the others hardly touch a file of anybody else.

### 14.1 `haiku_core` (D1)

```rust
// dimension_heights.rs
pub const END: Self = DimensionHeights { min_y: 0, height: 320, logical_height: 320 };
pub const AETHER: Self = DimensionHeights { min_y: 0, height: 256, logical_height: 256 };

// dragon_act.rs      the codes are append-only
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum DragonAct {
  #[default] Unmet = 0, Coming = 1, Circling = 2, LockBreaks = 3, Angry = 4,
  ByArrows = 5, ByHand = 6, Falling = 7, Gone = 8,
}
// tower_stage.rs, tower.rs, tower_look.rs
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum TowerStage { #[default] Whole = 0, Broken = 1, Torn = 2, Down = 3 }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Tower {
  pub stage: TowerStage,
  /// Ticks since the glass broke while it is `Broken`; since the last blow at any ruin while it is `Torn`; else 0.
  pub clock: u32,
  /// Which sixths of the ruin she has struck, one bit each.
  pub struck: u8,
}
impl Tower {
  pub const LANDS: u32 = 76;
  pub const SURGES: u32 = 200;
  pub const BLAST: u32 = 300;
  pub const FALLS: u32 = 900;
  pub fn look(&self) -> TowerLook;
  /// The ticks to the blast while the crystal lies on the floor.
  pub fn left(&self) -> Option<u32>;
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TowerLook { pub blown: bool, pub struck: u8 }        // Default: whole
impl TowerLook { pub const RUIN: TowerLook = TowerLook { blown: true, struck: 63 }; }

// stone_patch.rs: bits 0 to 5 struck, 6 blown, 7 raised, 8 razed, 9 mixed (something of a player's lay there before
// it was raised), 10 raze, then raise (dragon reset)
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct StonePatch(pub u16);
// town_record.rs
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TownRecord {
  /// The chunks whose part of the town was written, or was there from the generator.
  pub laid: Vec<ChunkPos>,
  /// The lots that may stand and those that never will, one bit each (9.1). In neither: not looked through yet.
  pub open: u32,
  pub shut: u32,
  /// The places of the gate home and of the old gate: 0 not chosen yet, 1 to 3, 4 none was free (9.1).
  pub gates: [u8; 2],
  /// Whether he had his gift.
  pub gift: bool,
}

// dragon_record.rs
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DragonRecord {
  pub act: DragonAct,
  pub clock: u32,
  /// The parts of her heart that are left, 6 to 0.
  pub hearts: u8,
  pub towers: [Tower; 4],
  pub old_way: Option<bool>,
  pub knew_house: bool,
  pub stones: Vec<(ChunkPos, StonePatch)>,
  pub town: TownRecord,
}
// story_tick.rs: what the session tells the record in a tick
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct StoryTick {
  /// He is alive, no spectator, on the stage, and neither the loading screen nor an `Arrival` waits.
  pub on_stage: bool,
  /// He is off the 9 by 9 of Obsidian, or has stood on it for 200 ticks since he arrived. The session counts these
  /// ticks (D5). They are not saved.
  pub left_platform: bool,
  /// He has had her head within 30 degrees of his look for 5 ticks, or she has waited for 100.
  pub sees_her: bool,
  /// 8.4.
  pub landed: bool,
}
// end_gate.rs: the End Portals of stage and harbour that are not all the same
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum EndGate { Home, Old, Harbour }
// story_news.rs
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StoryNews { Begins(DragonAct), Lands(u8), Blast(u8), Down(u8) }
impl DragonRecord {                                    // Default: Unmet, 6 hearts, all whole; and Codec by 11.1
  pub const COMES: u32 = 282;
  pub const LOCK: u32 = 80;
  pub const BY_ARROWS: u32 = 250;
  pub const BY_HAND: u32 = 247;
  pub const WAITS_AT: u32 = 186;
  pub const FALL_ENDS: u32 = 1_200;
  pub fn tick(&mut self, now: StoryTick) -> Vec<StoryNews>;             // the table of 11.1
  pub fn break_glass(&mut self, tower: usize) -> bool;                  // false when it does not count
  pub fn strike_tower(&mut self, tower: usize, side: u8) -> Option<StoryNews>;
  pub fn strike_heart(&mut self, by_hand: bool) -> Option<StoryNews>;
  pub fn leave(&mut self);                                              // ByArrows, ByHand stay: 11.1
  pub fn opened(&mut self);
  pub fn is_ending(&self) -> bool;                                      // ByArrows to Falling: spared, gates shut
  pub fn glasses_broken(&self) -> u32;
  pub fn stage_stands(&self) -> bool;                                   // act < Falling
  pub fn patch(&self, chunk: ChunkPos) -> StonePatch;
  pub fn set_patch(&mut self, chunk: ChunkPos, patch: StonePatch);
  pub fn is_untouched(&self) -> bool;
}

// entity_id.rs
impl EntityId { pub const DRAGON: EntityId = EntityId(u32::MAX); }
// turn.rs: radians; yaw to her left, pitch nose down, roll left side up
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Turn { pub yaw: f64, pub pitch: f64, pub roll: f64 }
// placement.rs: where a piece of a model is; the axes are one texel long. `Place` of the program
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Placement { pub origin: Vec3, pub left: Vec3, pub up: Vec3, pub ahead: Vec3 }
impl Placement {
  pub fn facing(origin: Vec3, ahead: Vec3, roll: f64, unit: f64) -> Placement;
  pub fn at(&self, p: Vec3) -> Vec3;
  pub fn turned(&self, offset: Vec3, turn: Turn) -> Placement;
}
// segment_gap.rs: the least distance of two segments, and the shares of their lengths at which it lies (`gap` of the
// program)
pub fn segment_gap(a: (Vec3, Vec3), b: (Vec3, Vec3)) -> (f64, f64, f64);
```

### 14.2 `haiku_save`, `haiku_content`, `haiku_world`, `haiku_player`

```rust
// D1: save/src/level_data.rs: pub dragon: DragonRecord, DRAGON_TAG = 0xCC. save/src/world_save.rs
// also one that waits; takes nothing out
impl WorldSave { pub fn holds_chunk(&mut self, pos: ChunkPos) -> Result<bool, SaveError>; }
// and send_level sends the record twice when it holds the tag and the file that was read did not (11.5)
// D1: player/src/player.rs
//   pub spared: bool     runtime only; `hurt` gives nothing for every kind but GenericKill, the void included, and
//                        EntityStore::board takes nobody aboard a boat
//   pub fn revive(&mut self)     what `respawn` (:894) does up to the search for the place; `respawn` calls it
// D1: content: DamageType::Rammed, last in ALL (26). exhaustion 0.1, scaling Never, ignores_armor, pierces_shield,
// no_knockback, bypasses_effects; NOT bypasses_invulnerability. "{victim} stood in the way of the dragon"
// D1: world/src/chunk.rs
impl Chunk {
  /// This chunk in a dimension that has grown upward since it was saved.
  pub fn grown_to(self, heights: DimensionHeights) -> Chunk;
}
// D5: world/src/chunk.rs, world.rs, light_engine.rs. All of them mark what they change as dirty.
impl Chunk {
  pub fn is_bare_in(&self, sections: RangeInclusive<usize>) -> bool;
  /// Puts `lid` in the place of the sections from `from` up and works the heightmaps out. The light is the caller's.
  pub fn put_lid(&mut self, from: usize, lid: Vec<Section>, c: &Content);
}
impl World {
  /// insert_chunk, then light_chunk (light_engine.rs:148), which panics for a chunk that is not Full.
  pub fn insert_relit(&mut self, chunk: Chunk);
  /// Puts a copy of `sections` of the chunk `from`, blocks and light, into the Full chunk `to`, where they are bare.
  pub fn lift(&mut self, from: ChunkPos, to: ChunkPos, sections: RangeInclusive<usize>);
  /// Empties `sections` of the loaded chunk `pos` but for the cells of `left`, forgets what the lists of the world
  /// hold of the others (rods, hoppers, torches, places, scheduled ticks), and opens the sky over what is left. The
  /// light does not spread yet.
  pub fn raze(&mut self, pos: ChunkPos, sections: RangeInclusive<usize>, left: &[(BlockPos, BlockStateId)]);
  /// Lets the light of `pos` spread into its corners and over its borders: for a chunk whose neighbours were lifted
  /// too.
  pub fn even_light(&mut self, pos: ChunkPos);         // seed_inside and seed_borders (:233, :171)
}
// D3: world/src/ship_stock.rs: the eleven stocks of 9.2, with their arms in fixed_stock.rs and books.rs
```

### 14.3 `haiku_gen` (D4: stage; D3: harbour)

```rust
// stage_plan.rs. The cells are worked out once (OnceLock), relative to the middle: they are the same in every world
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StagePlan { /* the chunk whose low corner is the middle */ }
impl StagePlan {
  pub const TOP: i32 = 199;
  pub const LID: usize = 9;
  pub const REACH: i32 = 145;
  pub fn of_seed(seed: i64) -> StagePlan;              // Harbour::of, moved to the nearest corner of four chunks
  pub fn middle(&self) -> BlockPos;                    // at TOP + 1
  pub fn arrival(&self) -> BlockPos;                   // middle + (0, 8, 118), where his feet are
  pub fn is_platform(&self, feet: BlockPos) -> bool;   // the 9 by 9 of Obsidian
  pub fn holds(&self, at: Vec3) -> bool;               // from layer 144 up, within REACH + 20 across
  pub fn chunks(&self) -> Vec<ChunkPos>;               // 323: rock, and 15 blocks more
  pub fn ground(&self, x: i32, z: i32) -> Option<i32>; // the feet of one who stands in a column of the island
  pub fn to_rim(&self, x: f64, z: f64) -> f64;         // `shore`: blocks to the edge, bays too, below 0 beside it
  pub fn gate(&self, gate: EndGate) -> [BlockPos; 9];
  pub fn tower(&self, tower: usize) -> TowerSite;      // 0 Archive, 1 Fork, 2 Garden, 3 Stack
  pub fn tower_of(&self, chunk: ChunkPos) -> Option<usize>;
  /// The 11 sections of `chunk` from `LID` up; `None` where the stage does not reach. `gates`: with the portal cells
  /// of the old gate, of the gate to the harbour.
  pub fn lid(&self, chunk: ChunkPos, look: TowerLook, gates: (bool, bool), c: &Content) -> Option<Vec<Section>>;
  /// The cells of `chunk` that differ between two looks of its tower: where, what was there, what is. From above.
  /// Who writes them compares `BlockKind`s with what is there and never states: lamps go out, rails join anew, doors
  /// and barrels open.
  pub fn changes(
    &self, chunk: ChunkPos, from: TowerLook, to: TowerLook, c: &Content,
  ) -> Vec<(BlockPos, BlockStateId, BlockStateId)>;
  /// Whether the plan has a block of this kind in this cell in any of its looks. What is no such cell is his.
  pub fn owns(&self, cell: BlockPos, kind: BlockKind) -> bool;
  pub fn stocks_in(&self, chunk: ChunkPos) -> Vec<(BlockPos, ShipStock)>;
}
// tower_site.rs
impl TowerSite {
  pub fn floor(&self) -> BlockPos;                     // the middle of the obsidian floor: h 4
  pub fn glass(&self) -> CellBox;                      // the 25 panes: h 116
  pub fn crystal(&self) -> CellBox;                    // 3 by 3 by 4 over them, up to layer 319
  pub fn body(&self) -> CellBox;                       // "inside"
  pub fn crown(&self) -> CellBox;                      // the part of `body` from h 100 up: an arrow counts from here
  pub const TOP: RangeInclusive<usize> = 15..=19;      // the sections that fall as one piece
  pub fn chunks(&self) -> [ChunkPos; 4];
  // layer, and the cell from `floor`; from above, without those up to h 12
  pub fn lamps(&self) -> &'static [(i32, [i32; 3])];
  pub fn sector(&self, cell: BlockPos) -> u8;          // 7.3
}
// stage_piece.rs
pub const YARD_FROM_CHUNK: i32 = 393_216;
pub fn is_yard(pos: ChunkPos) -> bool;
// 0 to 3 room for the tops of the towers, 2 by 2 chunks, empty: World::lift fills them. 4 to 11 the outer pieces
pub struct StagePiece { number: usize }
impl StagePiece {
  pub const COUNT: usize = 12;
  pub fn new(number: usize) -> StagePiece;
  pub fn id(&self) -> ChunkPos;                        // (1 << 20, number)
  // in the yard, 32 chunks from piece to piece, chunk for chunk as on the stage
  pub fn chunks(&self) -> ChunkRect;
  pub fn home(&self, plan: &StagePlan) -> Vec3;        // whole blocks: the drift of a piece in its place
  pub fn way(&self) -> Vec3;                           // the way it flies, 1 long, level
  pub(crate) fn decorate(region: &mut ChunkRegion);
}
// generator.rs
impl Generator {
  // D4; the arm of the End in `decorate` asks for the yard before the docks
  pub fn stage_plan(&self) -> StagePlan;
  // D3; written after harbour_plan in `generate_terrain`, stocks in `decorate`
  pub fn harbour_town(&self) -> HarbourTown;
}

// harbour_town.rs, D3
impl HarbourTown {
  pub const LOTS: usize = 18;
  pub fn of_seed(seed: i64) -> HarbourTown;
  pub fn chunks(&self) -> ChunkRect;
  /// With the gate home in its first place, without the portal cells of the old gate, with the 57 lamps and the
  /// twelfth candle out.
  pub fn cells_in(&self, chunk: ChunkPos, c: &Content) -> Vec<(BlockPos, BlockStateId, Option<ShipStock>)>;
  pub fn lot(&self, lot: usize) -> Option<CellBox>;    // None for the ways
  pub fn lot_of(&self, cell: BlockPos) -> usize;
  pub fn cloth(&self) -> BlockPos;                     // (-16, 73, 44), where his feet come down
  // place: 0 to 2, as in `GATES` and `OLD_GATES` of the program
  pub fn arrival(&self, place: usize) -> (BlockPos, f32);          // 7 blocks south of the gate, looking south
  pub fn gate(&self, gate: EndGate, place: usize, c: &Content) -> Vec<(BlockPos, BlockStateId)>;       // Home, Old
  pub fn bell(&self) -> BlockPos;
  pub fn light(&self) -> BlockPos;                     // the lamp of the lighthouse
  pub fn sleeping_lamps(&self) -> Vec<BlockPos>;       // 57
  pub fn twelfth_candle(&self) -> BlockPos;
  pub fn log(&self) -> BlockPos;
  pub fn egg(&self) -> BlockPos;                       // (-16, 74, 56), on the southern post, which always stands
}
// great_ship.rs, D3: `near`, `nearest`, `decorate` and Generator::great_ship know her
pub const HARBOUR_SHIP: ChunkPos = ChunkPos { x: 1 << 20, z: 64 };
impl GreatShip { pub(crate) fn of_harbour(harbour: &Harbour) -> GreatShip; pub fn is_of_harbour(&self) -> bool; }
// ship_route.rs, D3: `of` for every other ship, with the common part taken out. ShipRoute::of asserts 1,000 blocks
// ahead
impl ShipRoute { pub(crate) fn outward(seed: i64, harbour: &Harbour, ship: &GreatShip) -> ShipRoute; }
```

### 14.4 `haiku_mobs`: plain values, one file each (D1), and the fight (D6)

```rust
// D1. What the End shows beside its blocks and entities
#[derive(Clone, Debug, Default, PartialEq)]
pub struct EndSight {
  pub mood: EndMood, pub shake: f32, pub motes: f32,
  pub rays: Vec<LightRay>, pub halos: Vec<Halo>, pub rings: Vec<LightRing>, pub bursts: Vec<Burst>,
  pub dragon: Option<DragonPose>, pub crystals: Vec<CrystalPose>, pub shades: Vec<ShadePose>, pub balls: Vec<BallPose>,
}
pub struct EndMood { pub sky: f32, pub tint: [f32; 3], pub light: f32, pub light_rgb: Rgb, pub fog: Rgb }
impl EndMood { pub const STILL: EndMood; /* its Default; and the seven others of 10.5 */
  pub fn toward(self, other: EndMood, share: f32) -> EndMood; }
pub struct LightRay { pub from: Vec3, pub to: Vec3, pub half: f32, pub rgb: Rgb, pub flow: Option<f32> }
// least: share of the distance
pub struct Halo { pub at: Vec3, pub reach: f32, pub least: f32, pub rgb: Rgb, pub strength: f32 }
pub struct LightRing { pub at: Vec3, pub radius: f32, pub width: f32, pub rgb: Rgb, pub strength: f32 }
pub struct Burst { pub at: Vec3, pub kind: BurstKind, pub age: f32, pub seed: u64 }
pub enum BurstKind { Rubble(BlockStateId), Dust, Embers, Shards }
// filled: 0 to 182 units; flash: 0 to 3
pub struct BossBar { pub name: String, pub look: BossBarLook, pub filled: i32, pub flash: u8 }
pub enum BossBarLook {
  Locked { studs: u8, lock: u8 }, Pieces { left: u8, falls: u8 }, Crystal, Clock { trembles: bool },
}
pub struct DragonFace { pub jaw: f32, pub corners: f32, pub lids: f32, pub bow: f32, pub tilt: f32 }
pub struct DragonPose {                                // `pose` of the program, in the land
  pub heart: Vec3, pub ahead: Vec3, pub roll: f64,
  pub doors: f64, pub neck: [Turn; 5], pub head: Turn,
  pub arm: [Turn; 2], pub hand: [Turn; 2],             // right, left
  pub fore_out: f64, pub fore: [f64; 3], pub hind: [f64; 3], pub tail: [Turn; 2],
  pub face: DragonFace, pub beat: f64, pub shine: f64, pub anger: f64, pub white: f64,
  pub glow: f64,                                       // her wounds light up from inside: at the cry, 0 to 1
}
impl DragonPose {
  pub const GLIDE: Self; pub const UP: Self; pub const DOWN: Self; pub const DIVE: Self; pub const LIE: Self;
  pub fn mix(&self, to: &DragonPose, share: f64) -> DragonPose; }
/// Every joint of a pose in the land, for the picture and for what hits her: `body` of the program without its boxes.
pub struct DragonFrame {
  pub body: Placement, pub doors: [Placement; 2], pub neck: [Placement; 5], pub skull: Placement, pub jaw: Placement,
  pub arms: [Placement; 2], pub hands: [Placement; 2], pub fore: [[Placement; 3]; 2], pub hind: [[Placement; 3]; 2],
  pub tail: [Placement; 12],
}
impl DragonFrame { pub const UNIT: f64 = 1.5 / 16.0; pub fn of(pose: &DragonPose) -> DragonFrame;
  pub fn eyes(&self) -> [Vec3; 2]; pub fn snout(&self) -> Vec3; pub fn balls(&self) -> [(Vec3, f64); 28]; }
pub struct CrystalPose { pub at: Vec3, pub turn: f64, pub lean: f64, pub glow: f64 }
// now: game time, partial
impl CrystalPose { pub fn of(seat: Vec3, pit: Vec3, tower: &Tower, now: f64) -> Option<CrystalPose>; }
pub struct ShadePose { pub feet: Vec3, pub yaw: f64, pub head: Turn, pub step: f64, pub jaw: f64 }
pub struct BallPose { pub at: Vec3, pub velocity: Vec3, pub seed: u64 }

// D6, folder dragon/
pub struct SkyField { pub middle: Vec3, pub rim: f64, pub towers: [SkyTower; 4] }
pub struct SkyTower { pub pit: Vec3, pub half: f64, pub seat: f64 }     // the record says whether it stands
pub struct Land<'a> { pub free: &'a dyn Fn(Vec3, Vec3) -> bool, pub ground: &'a dyn Fn(i32, i32) -> Option<i32> }
/// What the fight knows of the player in one tick.
pub struct Foe {
  pub before: Vec3, pub feet: Vec3, pub eye: Vec3, pub look: Vec3, pub reach: f64,
  pub inside: Option<usize>, pub swings: bool, pub blocked_at: Option<f64>, pub peaceful: bool,
}
// not saved
pub enum Hunt { Ring, ToRuin(u8), AtRuin(u8), Round, WayIn, Line, Climb, Volley }
pub enum ArrowFate { Rings { at: Vec3, velocity: Vec3 }, Heart }
pub struct FlightLeg { /* `Leg` of the program */ }     // new, in_ticks, at, motion, bends
pub struct DragonFight { /* her, fireballs, embers, shades, his arm */ }
impl DragonFight {
  pub fn begin(field: SkyField, rng: Rng) -> DragonFight;
  /// Puts her where the record has her, after a load or a command.
  pub fn settle(&mut self, story: &DragonRecord, foe: Option<&Foe>);
  /// One tick, after the clocks of the record have moved: she moves, the blade is asked, then the arrows in the order
  /// of their share of the tick, then the hit, which falls away when blade or arrow struck. `foe` is None when there is
  /// nobody to fight: then every arrow that meets her rings. An arrow that is not named in the answer flies on.
  pub fn tick(
    &mut self, story: &DragonRecord, foe: Option<&Foe>, arrows: &[(EntityId, Vec3, Vec3)], land: &Land<'_>,
  ) -> (Vec<FightEvent>, Vec<(EntityId, ArrowFate)>);
  /// The rest of his arm from 0 to 1 while a pass is on its way, else None.
  pub fn arm_rest(&self) -> Option<f32>;
  pub fn heart_open(&self) -> bool;
  pub fn passes_in(&self) -> Option<u32>;               // the ticks until she passes him
  /// She comes there in so many ticks and lies down, the tip of her snout at `snout`, her head toward `toward`. Called
  /// at 44 of the end by hand, and at most once more.
  pub fn lie_before(&mut self, snout: Vec3, toward: Vec3, ticks: u32);
  pub fn pose(&self, partial: f64) -> Option<DragonPose>;
  pub fn shades(&self, partial: f64) -> Vec<ShadePose>;
  pub fn balls(&self, partial: f64) -> Vec<BallPose>;
  pub fn force(&mut self, hunt: Hunt);
}
pub enum FightEvent {
  Flap, Growl, Roar, Shoots, Rings(Vec3), Burst { at: Vec3, breaks: bool }, Embers(Vec3),
  Hurt { points: f32, kind: DamageType, from: Vec3 }, Rammed { from: Vec3 }, Throw(Vec3),
  Blow { tower: u8, side: u8, at: Vec3 }, HeartStruck { at: Vec3, by_hand: bool }, TiredArm(Vec3),
  ShadeScreams(Vec3), ShadeLeaps(Vec3),
}
// D1: projectile.rs: `fly` sets prev_pos before both the Blocked and the Flying end. entity_store.rs:
impl EntityStore {
  /// The arrows that flew in the last tick of the store, with the middle of their box before and after, also those
  /// that stuck at the end of it (`stuck_ticks` is 0).
  pub fn flying_arrows(&self) -> Vec<(EntityId, Vec3, Vec3)>;
  /// The arrows that stick in cells within `area`.
  pub fn arrows_stuck_in(&self, area: Aabb) -> Vec<(EntityId, BlockPos)>;
  /// Frees the arrow `id` from where it sticks and lets it fly on from `at` with `velocity`.
  pub fn turn_arrow(&mut self, id: EntityId, at: Vec3, velocity: Vec3);
}
```

### 14.5 `haiku_render`

```rust
// D1: scene.rs: pub sight: Option<&'a EndSight> (13 places build a Scene); hud_state.rs: pub boss_bars: Vec<BossBar>,
// pub boss_scale: u32, pub arm: Option<f32>
// D1 calls, with empty bodies, in draw_world after the entities of the land, inside the same marks, so that
// `shift_since` moves them:
// sight_draw.rs, owner D2
pub(crate) fn push_sight(
  batch: &mut FlatBatch, textured: &mut TexturedBatch, models: &EntityModel, light: &LightMap,
  sight: &EndSight, eye: Vec3, near: f64,
);
//   light: that of the frame, made in draw_world (renderer.rs:668), with settings, Night Vision and mood in it.
//   push_sight works out lit = light.sample(0.0, 15.0) once. near: 0.85 of the render distance in blocks
// D2: skin_key.rs: Dragon, Crystal, Shade, Ball. entity_model.rs, beside set_wings (:669):
// refused unless a whole number of times its sheet
pub fn set_fight_picture(&mut self, key: SkinKey, picture: Option<PackImage>);
// dragon_net.rs, dragon_draw.rs, dragon_face_draw.rs, crystal_draw.rs, shade_draw.rs
pub(crate) fn push_dragon(
  batch: &mut FlatBatch, models: &EntityModel, lit: Rgb, pose: &DragonPose, eye: Vec3, near: f64,
);
pub(crate) fn push_crystal(
  batch: &mut FlatBatch, models: &EntityModel, lit: Rgb, pose: &CrystalPose, eye: Vec3, near: f64,
);
pub(crate) fn push_shade(batch: &mut FlatBatch, models: &EntityModel, lit: Rgb, shade: &ShadePose, eye: Vec3);
pub(crate) fn push_ball(batch: &mut FlatBatch, models: &EntityModel, lit: Rgb, ball: &BallPose, eye: Vec3);

// D7: glow_batch.rs, glow_triangle.rs, glow_shapes.rs, burst_draw.rs, boss_bars.rs
impl GlowBatch {
  pub(crate) fn push(&mut self, corners: [Vec3; 3], light: [[f32; 3]; 3]);
  pub(crate) fn bytes(&self, eye: Vec3, fog: &Fog, blocks: f64) -> Vec<u8>;
  pub(crate) fn fill(&self, fb: &mut Framebuffer, cam: &Camera, fog: (&Fog, f64));
}
pub(crate) fn push_bursts(batches: (&mut TexturedBatch, &mut GlowBatch), bursts: &[Burst], eye: Vec3, world: &World);
// boss_bars.rs: the units that they take
pub(crate) fn draw(gui: &mut GuiPainter<'_>, bars: &[BossBar]) -> i32;
//   gui_painter.rs: blit_fit_span(at, image, size, columns: Range<i32>), the body of blit_fit_columns (:414)
//   target_readout.rs:57: draw(gui, lines, top: i32)
```

### 14.6 `haiku_audio` (D8)

```rust
pub enum MusicTrack { Fight, Anger, Fall }             // event, raise, pitch, goes_round, by 10.2
pub struct MusicCue { pub track: MusicTrack, pub level: f32, pub pitch: f32 }
impl Sound { pub fn is_of_fight(self) -> bool; }       // the 17 rows of 10.3: open_default does not decode them
impl Audio {
  /// Has `cue` play, or nothing. The same track goes on and glides; another one takes its place, and the old one
  /// fades. 95 percent of every change is done after `fade` seconds. Called in each tick it does nothing while
  /// nothing changes, and a track that has come to its end is not begun again. It goes on in a pause.
  pub fn set_music(&self, cue: Option<MusicCue>, fade: f32);
  pub fn ready_fight(&self);
}
// music_tank.rs: one writer, one reader, no lock, no unsafe code: cells of AtomicU32, `put` stored with Release, read
// with Acquire
// music_feed.rs, music_line.rs, music_source.rs, music_desk.rs (held by DeviceOutput beside `voices`; `follow` there
// calls it)
```

### 14.7 `haiku_game`: the hooks that D1 lays, and who fills them

Each file below is made by D1 with these functions, neutral (nothing, `None`, `false`, an empty list, the value it was
given), and belongs to its unit alone. Such a file has `#![allow(dead_code)]` at its head until its unit takes the
line away.

```rust
// session/story.rs, D5
// last in `create`, and in `switch_dimension` after the fleet is opened
pub(super) fn open_story(&mut self) -> Result<(), GameError>;
pub(super) fn leave_story(&mut self);                                    // beside leave_ships (travel.rs:316)
// after tick_ship (session.rs:715): the glass, the crystals that are struck, the clocks, their news, `spared`
pub(super) fn tick_story(&mut self);
// in `adopt`, after grown_to and before the chunk goes in: true: insert_relit. It does nothing and gives false unless
// the chunk is Full. It takes the block entities of all cells that it changes out of `loaded` and keeps them
pub(super) fn agree_loaded(&mut self, loaded: &mut LoadedChunk) -> bool;
// in `finish_ready` (session.rs:1422), right before finish_chunk: every chunk that was not Full in the files
pub(super) fn agree_new(&mut self, pos: ChunkPos);
// at the end of `adopt`, and after finish_chunk: containers just raised get their stocks, what was kept is spilled
pub(super) fn settle_land(&mut self, pos: ChunkPos);
// first in `begin_save`, and in `switch_dimension` before the first capture: what still waits for the cloth falls at
// his feet
pub(super) fn drop_waiting(&mut self);
// in `travel` (:188). D1: the platform of today. By the seed and the record alone
pub(super) fn end_landing(&self) -> (Landing, BlockPos);
// the arms Stage and Quay of `finish_arrival`: stand_at, face, begin_save
pub(super) fn land_on_stage(&mut self, landing: Landing);
// first in `tick_portal`, before the timer: from K to the landing no End Portal of the End does anything
pub(super) fn gates_shut(&self) -> bool;
// in `travel`, before every End Portal of the End leads home (:177): Old and Harbour go to take_gate, all else home
pub(super) fn gate_at(&self, cell: BlockPos) -> Option<EndGate>;
// a trip inside the End, in this order: close_menu, sign and book away, leave_boat, forget_pearls, hush, begin_save()
// (which writes nothing any more once an Arrival waits); he is held until it is written, and stays when the disk
// refuses it (R720); the Arrival, travels += 1, fleet.zones and fleet.no_spawn to
// NoSpawnZones::none() (1.3, point 5), wait_at_focus, portal_timer.arrived()
pub(super) fn take_gate(&mut self, gate: EndGate) -> Result<(), GameError>;
// alive, no spectator, StagePlan::holds, the stage stands; near_stage: 10
pub(super) fn is_on_stage(&self) -> bool;
pub(super) fn near_stage(&self) -> bool;
// the box of the stage while it stands, for guard_ships, which hands it to set_no_spawn_zones alone (4.5)
pub(super) fn story_no_spawn(&self) -> Option<([i32; 3], [i32; 3])>;
// dead on the stage while she lives (11.3). D1 asks it in `wake_dimension`, which takes the place of
// player.respawn_dimension() in `respawn`, `update_chunks` and `finish_respawn`; respawn_centres adds the arrival
pub(super) fn wakes_on_stage(&self) -> bool;
// in finish_respawn, when the land round the arrival is Full: revive, stand_at(arrival), face north
pub(super) fn wake_on_stage(&mut self);
pub(super) fn holds_saves(&self) -> bool;                                // in save_schedule: from K to the landing
// where a crystal rang in this tick, and whose: for show_crystals and the score
pub(super) fn crystal_rings(&self) -> &[(u8, Vec3)];
pub(super) fn story_command(&mut self, op: DragonOp) -> Result<CommandOutput, CommandError>;
// session/stones.rs, D5
// after tick_story: towers, lamps, island, light
pub(super) fn tick_stones(&mut self);
pub(super) fn settle_stones(&mut self);                                  // in settle_for_good, before process_light
pub(super) fn piece_sights(&self) -> Vec<ShipSight>;                     // ship_sights puts them behind the ships
// in kept_rects (voyage.rs:247): pieces that are due, the stage, from LockBreaks on the cloth with its neighbours
pub(super) fn story_rects(&self) -> Vec<ChunkRect>;
pub(super) fn show_crystals(&self, sight: &mut EndSight, partial: f32);
// session/skyfall.rs, D5
// right before tick_player, not while `waits`
pub(super) fn guide_fall(&mut self);
pub(super) fn catch_in_the_void(&mut self);                              // the same: 8.5, and the last floor
// one more reason for `waits` (session.rs:776)
pub(super) fn hangs(&self) -> bool;
pub(super) fn ticks_to_land(&self) -> Option<u32>;
pub(super) fn landed_since(&self) -> Option<u32>;                        // for the score alone; not saved
pub(super) fn catch_veil(&self, partial: f32) -> Option<(Rgb, f32)>;
pub(super) fn stand_at(&mut self, cell: BlockPos);                       // 4.4: the one way to set him down
// session/town.rs, D3
// after tick_ship: lots, one chunk, what waits for her death, the gift
pub(super) fn tick_town(&mut self);
pub(super) fn town_wakes(&self) -> bool;
// session/dragon.rs, D6
pub(super) fn tick_dragon(&mut self, input: &PlayerInput);               // before tick_fights (:805)
// called by D5 after a load, a return and every command
pub(super) fn resume_fight(&mut self);
// voice_of answers with it for EntityId::DRAGON
pub(super) fn dragon_head(&self, partial: f32) -> Option<Vec3>;
// D1: true. For StoryTick; true after 100 ticks at WAITS_AT
pub(super) fn sees_her(&self) -> bool;
pub(super) fn show_fight(&self, sight: &mut EndSight, partial: f32);
pub(super) fn fight_news(&self) -> &[FightEvent];                        // those of this tick, for bars and score
pub(super) fn passes_in(&self) -> Option<u32>;
pub(super) fn heart_open(&self) -> bool;
pub fn arm_rest(&self) -> Option<f32>;                                   // read by app/hud_bridge.rs for HudState::arm
pub(super) fn fight_command(&mut self, op: DragonOp) -> Result<CommandOutput, CommandError>;
// session/posing.rs, D2
pub(super) fn show_pose(&self, sight: &mut EndSight, partial: f32);
pub(super) fn pose_command(&mut self, op: DragonOp) -> Result<CommandOutput, CommandError>;
// session/bars.rs, session/trial.rs, D7
pub(super) fn tick_bars(&mut self);                                      // after tick_score
pub fn boss_bars(&self) -> Vec<BossBar>;                                 // read by app/hud_bridge.rs
pub(super) fn beat_bars(&mut self);                                      // called by D8 with each beat of the heart
pub(super) fn show_trial(&self, sight: &mut EndSight, partial: f32);     // what `dragon mood` and `burst` show
pub(super) fn light_command(&mut self, op: DragonOp) -> Result<CommandOutput, CommandError>;
// session/score.rs, D8
pub(super) fn tick_score(&mut self);                                     // after cross_airs, before play_cries (:823)
pub(super) fn show_score(&self, sight: &mut EndSight, partial: f32);
pub(super) fn flash_veil(&self, partial: f32) -> Option<(Rgb, f32)>;     // last in `veil`
// one more to choose from in play_wind (session.rs:1955)
pub(super) fn story_wind(&self) -> f32;
pub(super) fn score_command(&mut self, op: DragonOp) -> Result<CommandOutput, CommandError>;
// session/sight.rs, D1, finished: None outside of the End, else show_crystals, show_fight, show_pose, show_score,
// show_trial in this order
pub fn end_sight(&self, partial: f32) -> Option<EndSight>;
// session/dragon_cmd.rs, D1, finished: gives each DragonOp to the function of its unit
// dragon_op.rs, D1: one member for each line of 11.4, all parsed, listed and completed in command.rs and game.rs
// game.rs, D1: pub fn boss_scale(&self, framebuffer_w: u32, framebuffer_h: u32) -> u32
```

**The order of a tick** (new lines only): `update_chunks` (agree_loaded, agree_new, settle_land) .. tick_harbour,
tick_ship, **tick_town, tick_story, tick_stones** .. blocks, spawner, block entities .. **guide_fall,
catch_in_the_void**, player, entities, explosions .. **tick_dragon**, tick_fights .. cross_airs .. **tick_score,
tick_bars**, play_cries .. the light, the bath, the portals, the saves. He moves, then the arrows, then she: when she
is asked, all three have a place at the beginning of the tick and one at its end.

The arrows of `flying_arrows` in `tick_dragon` are those of this tick; in `tick_story`, which runs before the entities,
those of the last one. The crystal therefore answers one tick late, and the arrow is set back to where it met it.

**What the events do** (`session/dragon.rs`): `Blow` calls `record.strike_tower`, `HeartStruck` calls `strike_heart`
and `begin_save` when it decides; `Rammed` and `Hurt` go through `Player::hurt`; `Throw` writes `body.velocity` and
clears `on_ground` after it, turned from the edge by `StagePlan::to_rim`; `Burst` with `breaks` calls `explode`; an
arrow that strikes is removed (`EntityStore::remove`), one that rings goes through `turn_arrow`; `TiredArm` only
sounds. In Peaceful `Rammed` only throws.

**What the news do** (`session/story.rs`): `Blast` deals the harm of 7.2, throws him out of the box, lifts the top and
starts the stones; `Down` begins a save; `Begins(ByArrows)` and `Begins(ByHand)` set him out of a boat and begin a
save; `Begins(Falling)` starts 8.3; `Begins(Gone)` saves.

**Who is heard**: D6 plays no sound and draws no light; `tick_score` reads the record, `fight_news`, `crystal_rings`
and `passes_in`, and `show_score` reads `sight.dragon` and `sight.crystals`, which the functions before it have
filled: beams, halos and the rings of the clock start from there.

## 15. The units

Eight. **D1 first and alone**; the other seven at the same time, in separate copies of the tree in which D1 is joined.
Where a unit has two writers the second begins with the files of the first. Lines are estimates, tests apart. The lead
gives the rows of docs/architecture.md, R640 for D1 to R647 for D8; tests begin with their number.

### D1. The ground (2,150 and 850, two writers one after the other)

- *First*: `core` (14.1), `save` (the tag, `holds_chunk`, the level twice), `content` (`Rammed`), `world/chunk.rs`
  (`grown_to`, `scan_down`), `player` (`spared`, `revive`), `mobs` (the plain values of 14.4 with `mix`,
  `DragonFrame`, `CrystalPose`; `fly`, and the three functions of `entity_store.rs`; `board` refuses one who is
  spared).
- *Second*: `render/scene.rs`, `hud_state.rs`, the empty `sight_draw.rs` and its call with the light map of the frame;
  `app` (`app.rs`, `headless.rs`, `hud_bridge.rs`); in `game` all hooks and files of 14.7, `Landing::{Stage, Quay}`
  with their arms, `wake_dimension`, `quiet_zones` up to layer 143, `guard_ships` with its two values and
  `Fleet::no_spawn`, `drawn_distance` with the arm of 4.5, `knows_the_dream`, `dragon_op.rs`, `command.rs`; `is_yard`
  with its three uses (`dirty_chunks`, `unload_chunk`, `capture_unload`). The literals of `LevelData` are 14 (list in
  world.md, 6.2).
- *To see*: a block at layer 319 in the End; his world opens and nothing is different; `dragon status`.
- *Tests*: a chunk of 16 sections in each status reads into 320 layers with the light of every old cell, is not marked
  as changed, and is the same after a second save; `scan_down` against the old one on random chunks; the record by a
  random walk as in 11.1, with deaths, and through its codec at every step; cut off it is an error, untouched it
  writes no byte, an old level reads, and 0xCC is no first byte of a stronghold record (the r550 test); after the
  first write with the tag `level.dat_old` has it too; a first visit to the stage lets no bed lead into the dream; one
  who is spared is hurt by nothing but `/kill`, also in the void and while he strikes, and boards no boat; `revive`
  and `respawn` leave the same player; an arrow of speed 3 that sticks gives its whole step in the tick in which it
  sticks, and none in the next; frames of the five poses against the program; `segment_gap` against 1,000 steps; every
  `DragonOp` is parsed; after a trip inside the End the zones are those of before; in each hook the game is as before.

### D2. Her body and her face (1,200 and 420). Starts from D1 alone, joined second: the smile hangs on it

- *Files*: `render/` `sight_draw`, `dragon_net`, `dragon_draw`, `dragon_face_draw`, `crystal_draw`, `shade_draw`,
  `skin_key`, `entity_model`, `texture_pack`, `gpu_skins` if the sheet must grow; `app/texture_setup.rs`;
  `game/session/posing.rs`. Section 6.1, 6.2, 7.1, the boxes of 6.7, `glow` of 8.1.
- *To see*: `dragon pose dive`, `lie`, `cry`, `smile`, in both packs. **The lead takes a picture of the smile, and of
  the cry 56 layers up from 40 blocks aside, at a field of view of 109.6 degrees before D6 is joined, and shows them
  to the owner.**
- *Tests*: the nets against the pack's picture, as `check_picture`; `cut` on all six sides; both ways of drawing show
  the same dragon to 2 of 255; the heart in DIVE is seen whole from 4 to 40 blocks before her; a picture of the wrong
  size is refused; she is drawn at 300 blocks with a render distance of 12; her skin follows the light map that
  `push_sight` is given, eyes and heart do not.

### D3. The harbour (1,350 and 600)

- *Files*: `gen/harbour_town.rs`, `great_ship.rs`, `ship_route.rs`, `generator.rs` (two lines, `harbour_town`);
  `world/ship_stock.rs`; `items/book_id.rs`, `render/books/*.txt`, `book_texts.rs`; `game/fixed_stock.rs`,
  `session/books.rs`, `session/town.rs`, `sailing.rs` (`sail_on`), `near_ship.rs` (`site_boxes`), `moorings.rs`
  (`HARBOUR_REACH`). Section 9, and the gift of 8.4.
- *Assumes* D1 alone.
- *To see*: the whole town under an open sky, by `ship board` and on foot; the ship sails out and he wakes in the
  Æther.
- *Tests*: `port_hash` of the harbour (with the lamps, the candle and the old gate as the program has them) and the
  count of each role; no cell of `HarbourPlan` changes; the walk from the cloth to each place of `PLACES`; three free
  cells at both ends of every stair; the plan is whole in any order of chunks; a foreign block in a lot leaves out
  that lot alone, for good, also after a load; **a gate whose place is taken stands in the next one**, all three taken
  and `old_way` yes: the End Portal leads to (100, 50, 0); each stock is given once; **the gift comes once and is never
  lost**: a quit 1 tick after the landing, `Gone` by `/kill` in the fall, by wings, with the cloth not loaded, with
  the cell of the egg taken; from the middle of the cloth the egg is in free sight; the harbour's ship wakes, sails
  2,400 blocks and is back at her quay after a dream; a ship that heads east with nobody aboard, or a dead man, never
  comes nearer to the quay than `SLEEP_BEFORE_END`; a level opened aboard a docked ship of each of the four headings
  shows one hull at each quay.

### D4. The stage (1,700 and 650, two writers)

- *First*: `gen/stage_plan.rs`, `stage_cells.rs` (the helpers of the program: `fill`, `sput`, `flight`, `base`, `pit`,
  `shaft`, `crown`, `balcony`), `stage_island.rs` (with `shore`, the bays, the stump, the gates), `tower_archive.rs`,
  `tower_fork.rs`, `tower_site.rs`.
- *Second*: `tower_garden.rs`, `tower_stack.rs`, `tower_wreck.rs`, `stage_piece.rs`, the arm of the yard in
  `generator.rs`. Section 5, 7.3, and `shard` of section 19.
- *Assumes*: `ShipStock::{Tally, HouseRule, OilLeft, OilRight, Quiver}` (stand-in).
- *To see*: the pieces in the yard, by `/tp`; the rest with D5.
- *The port*: Python's `round` takes the even neighbour at a half: `f64::round_ties_even`; `mix` works on 32 bits.
- *Tests*: the hashes below; the stump is left by a drop alone, and from its foot one walks to each glass and to each
  gate; no portal cell stands nearer to the middle than 100 blocks; three free cells at both ends of every flight;
  nothing over 319, nothing under 158, no two towers in one chunk, nothing of a ruin in the sections 15 to 19;
  `changes` between any two looks and `lid` of the second agree; `owns` holds for every cell of every look; the plan
  is whole in any order of chunks; a piece of the island in its place is the stage, cell for cell.

```text
archive ae4945132cfe5344, after the blast 418e2540f83e5095, after her blows 626b8205e298a5b4
fork    24237c3f1d063a7b, after the blast 5fdea22e5f7be0d5, after her blows d8d1cffc90307996
garden  d79bef3b825e9476, after the blast 9389b7846ee00437, after her blows b1bd0f58894fde72
stack   61be9cba29316ea9, after the blast 6d61dab34d936b37, after her blows 1e71143fc3ea8a7b
harbour f42fe40cee54e28b
```

### D5. The story, the stones and the fall (1,600 and 1,000, two writers)

- *First*: `session/story.rs` with the pure `stone_agree.rs` (`agree(plan, record, chunk, c)`: raise, strike, raze;
  tested without a session; its answer names the cells that it changed), the glass and the crystal that is struck, the
  harm of the blast, all gates, the waking on the stage, the commands.
- *Second*: `world/` (`is_bare_in`, `put_lid`, `insert_relit`, `lift`, `raze`, `even_light`, `open_sky` taken out of
  `light_columns`, light_engine.rs:732), `session/stones.rs`, `session/skyfall.rs`, `skyfall.rs` (pure). Sections 4.4,
  7.1 to 7.4, 8.3 to 8.5, 11.
- *Assumes*: `StagePlan`, `TowerSite`, `StagePiece` (stand-in: a disc of End Stone, 136 blocks round, in the layers
  190 to 199, with four plain pillars of 9 by 9 that have a floor of Obsidian and a pane at the right places);
  `HarbourTown::{of_seed, cloth, arrival, gate}` (stand-in: fixed cells).
- **The rule of `agree`**, for a chunk that is `Full`, or in `agree_new` one step before it: (1) Not reached by the
  stage: nothing. (2) The stage stands and the chunk is not raised, or it is and `agree_new` finds it bare: is it bare
  in 9 to 19, the lid goes on whole, else each cell of air gets its block, and one that held something marks the chunk
  as mixed. (3) Its tower has fallen further than the patch says: sections 15 to 19 are emptied but for `left`, and
  below that `changes`, only where the cell still holds the KIND that the plan had. (4) `Falling` or `Gone`, raised and
  not razed: sections 9 up are emptied, in a mixed chunk without the cells that the plan does not own. (5) Marked
  "raze, then raise": (4), then (2). A chunk that was never raised is left alone for ever. The entry of every cell
  that it changed comes out of the `LoadedChunk`.
- *To see* (with D4): the portal leads to the stage; he drops from the stump, climbs, strikes the crystal, breaks the
  glass, leaps, the tower falls, the ruin falls by itself; four of them; `dragon wreck`: the fall to the harbour.
  **The whole story can be played without a dragon.**
- *Tests, the stones*: `agree` twice is once, for every pair of acts and looks; new land, saved land and land from
  before the stage give the same stage in any order; a stage chunk saved as `Terrain`, as `Decorated` and as `Full`,
  and one whose record was damaged, all come back whole and end no game; a mixed chunk keeps every foreign block;
  **a tower whose lamps went out, beside whose rails somebody dug and whose barrels stand open leaves no cell of the
  plan over the ruin**, also in a mixed chunk; tower down, `dragon reset`, `dragon wreck`, twice in a row: no block
  from layer 144 up; a full barrel in the Stack and a burning furnace on the island, each through leaving and
  returning in every act: nothing lost, nothing hangs on air; `lift` and `raze` leave light and lists as in a world
  that never had the stones, no rod, hopper, torch or scheduled tick; no light of a lamp stays behind a fallen tower.
- *Tests, the story*: a new world, land made in every order with one chunk a tick: all four towers are `Whole` when the
  screen opens; from gallery, rim and planks of each tower no arrow breaks the glass of another, from below `h` 100
  none breaks its own; staying, stairs and leap for all four towers with the harm of 7.2; the table of 11.3 row by row
  through `close` and `reopen`, a quit at every 7th tick from `K` to the landing; he dies on the stage in each act,
  presses Respawn, and stands on the stump; standing in each gate in each tick from `K` to the landing changes
  nothing; `leave` in `ByArrows` and back: she climbs again; every mixture of old and new files; a stack put into a
  chest, a step into the old gate, a close while it waits, a reopening: one stack.
- *Tests, the fall*: from 60 places, 280 to 310 ticks, within 4 blocks of the middle of the cloth, unhurt, with
  wings, in a boat, under a poured waterfall, in Creative, at a render distance of 2; a shaft at (20, 20) and a run
  over each bay end at the arrival, a leap from a quay and a house built under layer 128 do not; the arrival walled in
  by himself; a creature by command on the stage stays, none comes by itself, also with the lamps out; at a render
  distance of 12 the far towers are drawn from the arrival; the loading screen goes away; a tick of `dragon wreck` and
  of `dragon tower 2 blast` under 25 ms (frame bench).

### D6. The fight (2,500 and 1,150, two writers)

- *First*: `mobs/dragon/`: `flight_leg`, `ways` (rings, `shy`, `to_ruin`, coming, ruin, `way_in`, `the_line`,
  `off_again`, `ascent`), `sky_field`, `land`, `foe`, `hunt`, `fight_event`, `dragon`, `dragon_fight`, `fireball`,
  `embers`, `shade`.
- *Second*: `game/session/dragon.rs`, `before_his_eyes.rs` (pure), the commands. Sections 6.3 to 6.7, 7.4, 8.1, 8.2.
- *Assumes*: `StagePlan`, `TowerSite` (the stand-in of D5). She avoids towers that are `Whole` or `Broken`; a `Torn`
  or `Down` one is a ruin of 44 layers or 15.
- *To see*: she comes, circles, shoots; tears at ruins; phase two; both ends. Silent and without beams until D7 and
  D8.
- *Tests*: 10,000 drawn legs: turn, floor, ruins, distance from towers; while a crystal ticks she is never nearer to
  it than 40 blocks, nor to one who runs away from it than 30, and strikes the ruin between 536 and 640; **the men of
  `check_passes`** (they stand, walk, run, run and turn) in 600 passes: the bounds of 6.3; a man who runs from tower
  to tower is met by at least 2, 4 and 6 balls before the next blast; at least 8 Endermen leap nearer than 70 blocks
  and within 62 degrees of the north, between tick 90 and 280; in phase one no arrow changes anything but itself; a
  pass at 2.0 with an arrow at 3.0 never steps through the heart, for 10,000 lines, against 1,000 steps a tick, also
  with a wall one block behind it; heart and arrow that meet 1.5 blocks before him, and an arrow in the very tick of
  the hit: he lives; dead, no arrow counts; the straight hit at 1.59, the brush at 1.61; a tired arm rings and is
  brushed, a rested one ends it; a throw ends on the island and clear of the gates from 10,000 places; one arrow, one
  pass; Creative, totem, shield, Peaceful; every fight that is settled anew shows the act and hearts of its record;
  **the end by hand** as `check_hand`, and her plough stays on the island from 10,000 places; she lies still while he
  spins; the clock of the smile waits and goes on after 100.

### D7. The light and the bars (1,480 and 470)

- *Files*: `render/` `glow_batch`, `glow_triangle`, `glow_shapes`, `burst_draw`, `boss_bars`, `gpu_flat`, `gpu_world`,
  `gpu_world_frame`, `renderer` (the branch of `end_sky`, the glow), `camera` (the shake), `sky_input`, `sky_art`,
  `sky_renderer`, `gpu_sky_uniform`, `sky.wgsl`, `ui_sprite`, `gui_painter`, `hud` (`attack_indicator` too),
  `target_readout`; `game/session/bars.rs`, `trial.rs`. Sections 10.1, 10.4, 10.5.
- *Assumes* D1 alone.
- *To see*: `dragon bar ..` over his readout, in both packs; `dragon mood ..`, `dragon burst ..`. In the story: the
  bars of D5's crystals.
- *Tests*: six pieces and their edges in both packs; bar and readout never overlap at any scale; no painting while
  nothing changed; no bar and `STILL` at his old island and at the harbour in every act but `Falling`; the arm shows
  the smaller share; the glow is the same on both ways of drawing to 2 of 255 and hides behind a block; `STILL` is
  today's picture, texel for texel; a shake moves no direction of the look.

### D8. The music, the sounds and the score (2,050 and 780, two writers)

- *First*: `audio/` `music_track`, `music_cue`, `music_tank`, `music_feed`, `music_line`, `music_source`,
  `music_desk`, `audio`, `device_output`, `sound`, `sound_group`, `volume_slider`.
- *Second*: `game/session/score.rs` with `score_act.rs`, `score_rows.rs`. Sections 10.2, 10.3, 10.6, and beams, halos,
  rings and motes of 10.4.
- *Assumes*: the hooks of D5 and D6 (neutral), the record.
- *To hear*: `dragon music fight`, the slider, the pause; `dragon score arrows`.
- *Tests*: the tank gives back every frame in order with a slow and a fast reader; a track that goes round has no step
  larger than its own; a cue that comes twice starts nothing; each track and sound has its event and its file; a game
  that never enters the End has decoded none of the 17 rows; the levels after the factor lie within 1 dB; the rows are
  in order; no two flashes within 20 ticks; every sound is in reach of where it is heard; a load in the middle plays
  from the next row on; no track at his old island.

### 15.1 Shared files after D1

| file | who | what |
|---|---|---|
| `gen/generator.rs` | D3, D4 | the town and her ship; the yard and `stage_plan` |
| `game/session/moorings.rs` | D3 | `HARBOUR_REACH` alone; `guard_ships` is done by D1 |
| `render/hud.rs` | D7 | nobody else; `HudState::arm` is there from D1 |
| `world/ship_stock.rs`, `game/fixed_stock.rs`, `session/books.rs` | D3 | D4 has stand-ins |
| `render/entity_model.rs`, `renderer.rs` | D2; D7 | nobody else |
| `docs/architecture.md`, `README.md` of the crates, `lib.rs` | all | one row, one line each; the lead joins them |

## 16. The order of joining

| | joined | what there is to play |
|---|---|---|
| 1 | **D1** | the End is 320 layers high, all else as before |
| 2 | **D2** | `dragon pose`: her body, her cry from afar, **her smile**, judged before anything hangs on it |
| 3 | **D3** | the harbour: a town to walk through, a ship that sails out into the dream |
| 4 | **D4, D5** | four towers, crystals that tick and blow up, the wreck, the fall; times are measured |
| 5 | **D6** | the fight, from her coming to both ends |
| 6 | **D7** | beams, open heart that is seen from afar, bars, the sky |
| 7 | **D8** | music, sounds, the score: the whole |

After each: build, all tests, a walk by the lead with the commands of 11.4. After 4 and after 7 the owner plays. D1
needs the Æther joined; if it is late, D1 leaves out what stands in 9.4 and the lead adds it.

## 17. Risks

1. **The smile.** A nearly black head under a black sky. Step 2 shows it early; its knobs are the glow of the mouth
   line, the halo behind the head, the distance of 2.2.
2. **Light after a change in one go.** The rules of 4.2 keep every lamp of the plan inside what is lifted, not a torch
   that he hangs under the island. Then a pale spot stays until a block beside it changes.
3. **The first loading** of the stage, with 16 chunks, may take longer than the 1.5 to 2.5 s more that are estimated.
   Then `lid` goes to the workers (`StoredChunk::decode`), 40 lines.
4. **Is one blow fair, and is the chimney?** The model says so of the blow. The well at the end of the 15 seconds has
   not been tried by anybody: its 20 blocks are one constant. The first knobs stand in 12.
5. **She may look small**: at 109.6 degrees and 100 blocks she is some 120 of his 2,050 pixels wide.
6. **The boss track does not carry the fight.** Raised by 25 dB its coding noise is raised too. Another file is one
   word.
7. **The HUD** may cost more than 3 ms for a bar at his window. Then the beat no longer lights it.
8. **Flashing light**: the rules of 10.4 are held by a test, but there is no switch. It comes first if anybody else is
   to play this.
9. **The harbour is dark** until she is dead. If he does not like it in his own world, `raze`'s `open_sky` could let
   light through; not built.
10. **The dark towers**: after the lamps have gone out three of them have no lamp light on 76 to 95 of 100 steps. If
    it is unfair, every fourth lamp stays lit.
11. **Two that wait for each other**: `drawn_distance` must be the same for session and renderer, and no piece may be
    named behind the loading screen, or it stays for ever. Both have a test.
12. **Eight copies of rock** are 25 MB on the card. On a small one the pieces are left out, and the island goes in
    dust alone.
13. **A pass that follows him** is laid anew 10 to 15 times. Should she look restless, `RELAY` goes from 10 to 20. Who
    turns sharply all the time makes her break off one pass in eight: that is meant, and it costs him time.

## 18. What the owner decides

| question | built if he says nothing |
|---|---|
| Where does the stage hang? | over the harbour, 4,000 blocks out; the End Portal leads there while she lives |
| His old arrival place at (100, 50, 0)? | an old gate on the ground behind the new arrival, later at the harbour |
| His house at the harbour before she is dead? | a third gate beside it; no ship ends there any more (Æther) |
| His harbour in the shadow of the island until she is dead? | yes |
| Who falls over the rim before she is dead? | he is caught, loses 3 hearts, never the last, and stands at the arrival |
| Does death or leaving set anything back? | nothing; a tower whose glass is broken has blown up when he returns |
| Where does one wake who dies on the stage? | on the arrival stone while she lives, his things lie where he fell |
| Is the top of the tower a refuge from the blast? | no: 112 blocks away or not, it hurts as at 20 in the tower itself |
| May a crystal's glass be shot from the next tower? | no, only from the crown of its own (from `h` 100 up) |
| One arrow in each pass, so six passes at least? | yes; the heart shuts after a hit |
| Who survives the straight hit? | Creative and a totem; no armour, no shield. In Peaceful it only throws |
| How hard is the one blow? | 150 to 250 ms, and an arm at rest for half a second |
| A blow in time, but with a tired arm? | it rings and he is thrown, not killed; else hammering would always win |
| How large is she? | 65 blocks across, 70 long (R700; 26 and 22 at first) |
| How large are the crystals? | 3 by 3 by 4 blocks, as the wells allow |
| Is one safe on planks and gallery too? | yes, in the whole tower, until its crystal blows up |
| Do the lamps of a tower go out as its crystal falls? | yes |
| Real Endermen who roam the End? | not here: 24 figures of the scene. A unit of their own later |
| Do fireballs break blocks? | never in phase one; in phase two the ground over one who hides |
| What does he get? | 12,000 points of experience and the Dragon Egg, once, by the game description |
| What he builds on the island? | it goes with the island; what lies in his chests comes down at the cloth |
| Where does the harbour's ship sail? | 2,400 blocks out; he wakes in the Æther, and she is back at her quay |
| Something of his where a harbour building should stand? | that building is left out for good |
| Is the story of the log right (9.2)? | yes; none of it is needed to win |
| Music in phase two? | the boss track, two half steps higher. He should also hear `rubedo.ogg` |
| Music elsewhere? | none but the fight, the fall and the harbour |
| Does the scene of the smile wait for his eyes? | 5 seconds at most |
| A line of text at the end? | not a word |

## 19. The program of the places

It is the plan of section 5, 7.3, 8.3 and 9; where a sentence differs from it, the program is right. Cut it out of
this file and `exec` it with python3 in a namespace of its own. `stage()` builds the island, `harbour()` the harbour;
after `stage()` call `check_stage()`, `check_wreck()`, `check_pieces()`, `check_dark()`, `check_air()`, `times()`,
`check_port()`; `check_harbour(ship)` takes the text of the program of docs/end_ship_design.md, 19; `check_depth()`
stands alone. All together 45 s. What it printed for this file: 376 ends of stairs with 3 free cells at least; all
storeys reached; 0 traps in towers and harbour; 0 cells of today's harbour changed; the other places of the gates are
bare ground; 248 chunks with rock, 323 with those round it, 574 sections, 1,073,288 blocks; the hashes of D4.

<!-- PROGRAM PLACES -->
```python
import math
from collections import deque
from functools import lru_cache
AIR = 'air'
B, ROCK = {}, [lambda x, y, z: None]     # the cells that are written, and the land under them
def at(p): return B[p] if p in B else ROCK[0](*p)
def rng(r): return range(-r, r + 1)
CW = {'e': 's', 's': 'w', 'w': 'n', 'n': 'e'}
DIR = {'e': (1, 0), 'w': (-1, 0), 's': (0, 1), 'n': (0, -1)}
def turn(u, v, q):                       # quarter turns, clockwise from above (x east, z south)
  for _ in range(q % 4): u, v = -v, u
  return u, v
def turned(b, q):
  if b[:3] != 'up_': return b
  d = b[3]
  for _ in range(q % 4): d = CW[d]
  return 'up_' + d + b[4:]
def mix(*n):                             # a fixed draw from 0 to 99, for what shall look like chance
  h = 2166136261
  for k in n: h = ((h ^ (k & 0xffff)) * 16777619) & 0xffffffff; h ^= h >> 13
  return (h >> 7) % 100
FULL = set('end_stone bricks purpur pillar beam_x beam_z obsidian bedrock dark dark_edge glass violet brittle '
  'lamp froglight shelf crate bale barrel stove table plank log spruce oak roof tiles cloth cloth_mark bricks_red '
  'helm loom sail bed_foot bed_head shell concrete anvil ship crying'.split())
FREE = {None, AIR, 'carpet', 'rug', 'candle', 'candle_dead', 'door', 'water', 'portal', 'leaf'}
CLEAR = FREE | {'bars', 'glass', 'violet', 'brittle', 'chain', 'rod', 'lantern', 'flower'}
def is_up(b): return b is not None and b[:3] == 'up_'
def roomy(x, y, z, h=2): return all(at((x, y + k, z)) in FREE for k in range(h))
def stands(x, y, z):                     # feet in this cell, on a floor or a step
  under = at((x, y - 1, z))
  return (under in FULL or is_up(under)) and roomy(x, y, z)
def steps_of(p, fall=False, low=0):      # where one gets from p on foot; with `fall` also by stepping off an edge
  x, y, z = p
  for d, (a, b) in DIR.items():
    q = (x + a, y, z + b)
    s = at(q)
    if is_up(s) and s[3] == d and roomy(x, y, z, 3) and stands(x + a, y + 1, z + b):
      yield (x + a, y + 1, z + b)
    elif roomy(*q):
      k = 0
      while k <= y - low and at((q[0], y - 1 - k, q[2])) in FREE: k += 1
      if k > y - low: continue           # the void
      if k <= 1 or fall: yield (q[0], y - k, q[2])
def walk(start, fall=False, low=0):
  seen, line = {start: None}, deque([start])
  while line:
    p = line.popleft()
    for q in steps_of(p, fall, low):
      if q not in seen: seen[q] = p; line.append(q)
  return seen
def path(seen, goal):
  out = []
  while goal is not None: out.append(goal); goal = seen[goal]
  return out[::-1]
def traps(cells, home, low=0):           # the cells from which neither walking, a jump, nor falling leads home
  back, line = {}, deque()
  todo, known = deque(cells), set(cells)
  while todo:
    p = todo.popleft()
    x, y, z = p
    up = [(x + a, y + 1, z + b) for a, b in DIR.values()
          if roomy(x, y, z, 3) and at((x + a, y, z + b)) not in FREE | {'rail', 'bars'} and roomy(x + a, y + 1,
              z + b)]
    for q in list(steps_of(p, True, low)) + up:
      back.setdefault(q, []).append(p)
      if q not in known: known.add(q); todo.append(q)
  good, line = set(home), deque(home)
  while line:
    for q in back.get(line.popleft(), ()):
      if q not in good: good.add(q); line.append(q)
  return [p for p in known if p not in good]
def landings():                          # the free cells before the foot and after the head of every stair
  out = []
  for (x, y, z), b in B.items():
    if not is_up(b): continue
    a, c = DIR[b[3]]
    if at((x - a, y - 1, z - c)) != b:
      out.append((next(n for n in range(9) if n == 8 or not stands(x - a * (n + 1), y, z - c * (n + 1))), 'foot',
          (x, y, z)))
    if at((x + a, y + 1, z + c)) != b:
      out.append((next(n for n in range(9) if n == 8 or not stands(x + a * (n + 1), y + 1, z + c * (n + 1))), 'head',
          (x, y, z)))
  return sorted(out)
GLOW = {'lamp': 15, 'froglight': 15, 'rod': 14, 'brazier': 15, 'candle': 9, 'lantern': 15, 'portal': 15}
def light(cells):
  got, by = {}, {n: [] for n in range(16)}
  for p, b in cells.items():
    if b in GLOW: got[p] = GLOW[b]; by[GLOW[b]].append(p)
  for n in range(15, 1, -1):
    for p in by[n]:
      if got[p] != n: continue
      x, y, z = p
      for q in ((x + 1, y, z), (x - 1, y, z), (x, y + 1, z), (x, y - 1, z), (x, y, z + 1), (x, y, z - 1)):
        if got.get(q, 0) < n - 1:
          b = at(q)
          if b in FULL and b not in ('glass', 'violet', 'brittle', 'table'): continue
          got[q] = n - 1; by[n - 1].append(q)
  return got
def sees(eye, goal, clear=CLEAR):
  far = math.dist(eye, goal)
  n = int(far / 0.2) + 1
  last = None
  for i in range(1, n):
    t = i / n
    p = (math.floor(eye[0] + (goal[0] - eye[0]) * t), math.floor(eye[1] + (goal[1] - eye[1]) * t),
         math.floor(eye[2] + (goal[2] - eye[2]) * t))
    if p != last and at(p) not in clear: return False
    last = p
  return True

# ==== the stage ==============================================================================================
TOP, RIM = 199, 136                      # the top layer of the island, and its radius
CROWN = 116                              # the glass lies so many layers over TOP, and 319 is the crystal's highest
TOWERS = {'archive': (-64, -64, 0), 'fork': (64, -64, 0), 'garden': (64, 64, 2), 'stack': (-64, 64, 2)}
HILLS = ((112, 6, 26, 9), (-110, -8, 27, 10), (4, -112, 29, 12), (-112, 62, 18, 6), (112, 62, 18, 7),
         (22, -30, 9, 3), (-31, 20, 10, 3), (30, 34, 8, 2))
BAYS = ((-52, 116, 28), (52, 116, 28))   # bitten out of the south shore: the edge lies before him, left and right
def wobble(x, z):                        # stands for the edge noise of the seed (at most 9 blocks)
  a = math.atan2(z, x)
  return 4 * math.sin(3 * a + 1) + 3 * math.sin(7 * a + 2) + 2 * math.sin(17 * a)
def shore(x, z):                         # blocks to the edge, below 0 beside the island (StagePlan::to_rim)
  return min([RIM + wobble(x, z) - math.hypot(x, z)] + [math.hypot(x - a, z - b) - w for a, b, w in BAYS])
@lru_cache(None)
def crest(x, z):                         # the highest layer of a column of the island, or None
  if shore(x, z) < 0: return None
  return TOP + max([0] + [round(h * (1 - ((x - a) ** 2 + (z - b) ** 2) / w ** 2)) for a, b, w, h in HILLS])
@lru_cache(None)
def belly(x, z):                         # the lowest layer: a lens with roots of stone under it
  r = math.hypot(x, z) / (RIM + wobble(x, z))
  root = max(0.0, math.sin(x / 9.0 + 2 * math.sin(z / 23.0)) * math.sin(z / 8.0 + math.sin(x / 17.0)))
  return round(TOP - 3 - 26 * (1 - r * r) - 12 * root * (1 - r * r))
def stage_rock(x, y, z):
  if y > TOP + 12 or y < TOP - 42: return None
  hi = crest(x, z)
  return 'end_stone' if hi is not None and belly(x, z) <= y <= hi else None

# ---- the four towers: u is east, v south, h the layers over TOP, before the tower is turned -----------------
T = {}
STOREYS, HIGH = 12, 8
def fl(k): return 4 + HIGH * k           # the floor layer of storey k; 12 is the open gallery
def put(u, h, v, b): T[(u, h, v)] = b
def fill(us, hs, vs, b):
  for u in us:
    for h in hs:
      for v in vs: put(u, h, v, b)
SIDE = (('e', 0, -1), ('s', 1, 0), ('w', 0, 1), ('n', -1, 0))    # the way a flight climbs there, and outward
def side(s, t, r):                       # t along the climb, r outward from the middle
  d, a, b = SIDE[s % 4]
  e = DIR[d]
  return t * e[0] + r * a, t * e[1] + r * b
def sput(s, t, h, r, b): u, v = side(s, t, r); put(u, h, v, b)
def flight(s, h, lane, t0=-4, n=8, under='purpur', kind=''):
  for i in range(n):
    for r in lane:
      for k in range(2, 5): sput(s, t0 + i, h + i + k, r, AIR)
      sput(s, t0 + i, h + i + 1, r, 'up_' + SIDE[s % 4][0] + kind)
      if i: sput(s, t0 + i, h + i, r, under)
def ring(r):
  return [(u, v) for u in rng(r) for v in rng(r) if max(abs(u), abs(v)) == r]
def base(u0, u1, r, stone='bricks', cap='purpur', kind=''):   # plinth, obsidian floor, grand stair to the south
  for u in range(u0 - 3, u1 + 4):
    for v in range(-r - 3, r + 4):
      for h in (1, 2, 3): put(u, h, v, stone)
      put(u, 4, v, cap)
      for h in range(5, 9): put(u, h, v, AIR)
  for i in range(4):
    for u in rng(3):
      for h in range(1, 5 - i): put(u, h, r + 4 + i, stone)
      put(u, 4 - i, r + 4 + i, 'up_n' + kind)
  for u in (-4, 4): fill([u], range(1, 5), range(r + 4, r + 8), cap); put(u, 5, r + 7, 'rod')
def pit():                               # the floor on which the crystal lands
  fill(rng(3), range(0, 5), rng(3), 'obsidian')
def shaft(k, gap, post='pillar', rail='rail'):    # the well at storey k: four posts with a lamp, a rail, a gap
  f = fl(k)
  for u in (-3, 3):
    for v in (-3, 3): fill([u], range(f + 1, f + 8), [v], post); put(u, f + 4, v, 'lamp')
  if k:
    for s in range(4):
      for t in rng(2):
        if s % 4 != gap % 4 or abs(t) > 1: sput(s, t, f + 1, 3, rail)
def crown(iu, iv, s, planks, cap='purpur', post='pillar', rail='rail', kind='', foot=(7, 6)):
  f = fl(12)                             # the gallery, and on it the open lantern with the glass and two stairs
  for u in rng(iu + 1):
    for v in rng(iv + 1):
      if max(abs(u), abs(v)) >= 3: put(u, f, v, cap)
      if abs(u) > iu or abs(v) > iv: put(u, f + 1, v, rail)
  for u in (-3, 3):
    for v in (-3, 3):
      fill([u], range(f + 1, CROWN), [v], post)
      for h in (f + 4, f + 12): put(u, h, v, 'lamp')
  for u, v in ring(3): put(u, f + 8, v, cap); put(u, CROWN, v, cap)
  fill(rng(2), [CROWN], rng(2), 'brittle')
  for a in (s + 2, s + 3):               # the two sides of the rim that look at the island are clear
    for t in rng(2): sput(a, t, CROWN, 3, 'glass')
  flight(s, f, (5, 6), -3, 8, cap, kind); flight(s + 1, f + 8, (5, 6), -3, 8, cap, kind)
  for a, h in ((s, f + 8), (s + 1, CROWN)):
    for t in (5, 6, 7):
      for r in (4, 5, 6): sput(a, t, h, r, cap)
    u, v = side(a, *foot)
    fill([u], range(f + 1, h), [v], post)
  for t in range(-4, 5): sput(s + 1, t, CROWN, 4, cap)
  for p in planks:                       # three wide and three out over the void, with no rail
    e = (iv if p % 2 == 0 else iu) + 1
    for t in rng(1):
      sput(p, t, f + 1, e, AIR)
      for r in range(e, e + 4): sput(p, t, f, r, cap)
def balcony(s, k, r, cap, rail, half=2):          # a ledge before a doorway, open to the front
  f = fl(k)
  for t in rng(half + 1):
    for q in range(r + 1, r + 4):
      sput(s, t, f, q, cap)
      if abs(t) == half + 1: sput(s, t, f + 1, q, rail)
    if abs(t) <= half: sput(s, t, f - 1, r + 1, cap)
  for t in rng(1):
    for h in range(f + 1, f + 5): sput(s, t, h, r, AIR)

# ---- the archive: a square stern tower in three stages, lancets and shelves ---------------------------------
RA = [11] * 5 + [9] * 4 + [8] * 3 + [7]
def archive():
  base(-11, 11, 11)
  for k in range(STOREYS):
    f, r, s = fl(k), RA[k], k % 4
    for u in rng(r):
      for v in rng(r):
        m = max(abs(u), abs(v))
        if m == r:
          t = v if abs(u) == r else u
          for h in range(f + 1, f + 9):
            b = 'pillar' if abs(t) >= r - 1 else 'bricks'
            if abs(t) <= r - 3 and t % 4 == 0 and 2 <= h - f <= 6: b = 'glass'
            if h == f + 8: b = 'purpur'
            put(u, h, v, b)
        elif k == 0: put(u, f, v, 'bricks')
    if k:                                # the floor, and the ledge where the tower steps back
      for u in rng(RA[k - 1]):
        for v in rng(RA[k - 1]):
          m = max(abs(u), abs(v))
          if m >= 3: put(u, f, v, 'bricks' if m < r else 'purpur')
      for u in (2 - r, r - 2):
        for v in (2 - r, r - 2): put(u, f, v, 'lamp')
      for a in (-5, 5): put(a, f, 0, 'lamp'); put(0, f, a, 'lamp')
    for a in (1, 2):                     # shelves on the two walls that the stairs leave free
      for t in rng(r - 4):
        if t % 4 and not (abs(t) <= 1 and a == 2):
          for h in (1, 2, 3): sput(s + a, t, f + h, r - 1, 'shelf')
    if k and r > 8:
      sput(s + 1, 0, f + 1, 5, 'lectern'); sput(s + 1, 2, f + 1, 5, 'table'); sput(s + 1, 2, f + 2, 5, 'candle')
    shaft(k, k + 2)
  crown(6, 6, 3, (2, 1))
  for k in range(STOREYS):
    low = min(RA[k], RA[k + 1])
    flight(k, fl(k), range(low - 3, low))
  pit()
  for t in rng(2):
    for h in range(5, 10): put(t, h, 11, AIR)
  for k in (5, 9):
    for t in rng(1):
      for h in range(1, 4): sput(k + 2, t, fl(k) + h, RA[k], AIR)
  balcony(3 + 2, 3, 11, 'purpur', 'rail'); balcony(7 + 2, 7, 9, 'purpur', 'rail')
  for a in (-1, 1):                      # buttresses at the corners, and what stands on the steps
    for b in (-1, 1):
      for i in range(10, 14):
        for j in range(10, 14):
          if max(i, j) > 11 and i + j < 26:
            fill([a * i], range(5, 60 - 10 * max(i, j) + 90 - 6 * (i + j - 22)), [b * j], 'bricks')
      for r, f in ((10, fl(5)), (9, fl(9))):
        fill([a * r], range(f + 1, f + 6), [b * r], 'pillar'); put(a * r, f + 6, b * r, 'rod')
  for a in (-7, 7):
    for b in (-7, 7): fill([a], range(fl(12) + 1, 103), [b], 'pillar'); put(a, 103, b, 'rod')

# ---- the fork: two dark blades, and between them a nave of violet glass from the ground to the crown --------
def fork():
  dk = '_dark'
  base(-11, 11, 11, 'dark', 'dark', dk)
  for k in range(STOREYS):
    f = fl(k)
    even = k % 2 == 0
    for v in rng(10):
      for a in (-1, 1):
        for i in range(5, 12):
          wall = i in (5, 11) or abs(v) == 10
          for h in range(f + 1, f + 9):
            if not wall: continue
            b = 'dark_edge' if i in (5, 11) and abs(v) == 10 else 'dark'
            if i == 11 and abs(v) in (2, 6) and 2 <= h - f <= 5: b = 'glass'
            if abs(v) == 10 and i == 8 and 2 <= h - f <= 6: b = 'glass'
            if i == 5 and abs(v) <= 1 and 2 <= h - f <= 6: b = 'glass'
            put(a * i, h, v, b)
          if not wall: put(a * i, f, v, 'dark')
    for u in rng(4):
      for v in (-8, 8):
        for h in range(f + 1, f + 9):
          b = 'violet' if u % 4 else 'pillar'
          if h == f + 8: b = 'lamp' if u % 4 == 0 else 'beam_x'
          put(u, h, v, b)
      if k == 0: fill([u], [f], rng(9), 'dark')
    z = -5 if even else 5                # the bridge over the nave, and the doors at its ends
    if k:
      for u in rng(5):
        for j in rng(2):
          put(u, f, z + j, 'purpur' if abs(j) < 2 else 'beam_x')
          if abs(j) == 2 and abs(u) < 5 and not (abs(u) <= 1 and abs(z + j) == 3): put(u, f + 1, z + j, 'rail')
    for a in (-1, 1):
      for j in rng(1): fill([5 * a], range(f + 1, f + 4), [z + j], AIR)
      for v in (-9, 9): put(10 * a, f + 7, v, 'lamp')
      for u, v in ((6, 0), (9, 5), (9, -5)): put(a * u, f, v, 'lamp')
    if k: put(0, f, z, 'lamp')
  f = fl(12)
  for v in rng(10):                      # the roofs of the blades, and the two horns that go on to the top
    for a in (-1, 1):
      for i in range(5, 12):
        put(a * i, f, v, 'dark')
      for i in (9, 10, 11):
        for h in range(f + 1, 121):
          if abs(v) <= 10 - (h - f) * (0.35 + 0.15 * (11 - i)) and h <= 120 - 3 * (11 - i): put(a * i, h, v, 'dark')
  for a in (-1, 1): put(a * 11, 120, 0, 'rod')
  balcony(3, 4, 11, 'dark', 'rail_dark'); balcony(1, 9, 11, 'dark', 'rail_dark')
  crown(8, 7, 0, (2, 0), 'dark', 'dark_edge', 'rail_dark', dk, (5, 4))
  for k in range(STOREYS):
    flight(1 if k % 2 == 0 else 3, fl(k), range(-8, -5), -3, 8, 'dark', dk)
  pit()
  for u in rng(2): fill([u], range(5, 10), [8], AIR)

# ---- the garden: eight sides, open to the wind, beds of End Stone and trees of chorus -----------------------
RC = [10, 10, 10, 11, 11, 12, 12, 12, 11, 11, 10, 10]
def eight(u, v, r): return max(abs(u), abs(v)) <= r and abs(u) + abs(v) <= r + 5
def garden():
  base(-11, 11, 11)
  for k in range(STOREYS + 1):
    f, r = fl(k), RC[min(k, 11)]
    under = RC[k - 1] if k else r
    g = k + 2                            # the side of the gap in the parapet
    for u in rng(12):
      for v in rng(12):
        m = max(abs(u), abs(v))
        if m < 3 and k or not eight(u, v, max(r, under)): continue
        inner = eight(u, v, r - 1)
        bed = inner and m >= 8 and k < 12 and not (k == 0 and v > 5)
        for s in range(4):
          if any(side(s, t, q) == (u, v) for t in rng(1) for q in range(8, 13)) and s == g % 4: bed = False
        put(u, f, v, 'end_stone' if bed else 'bricks' if inner else 'purpur')
        if k == 12: continue
        for h in range(f + 1, f + 8): put(u, h, v, AIR)
        if bed:
          n = mix(u, v, k)
          if u % 2 or v % 2: pass        # odd rows stay free, so nobody is shut in between two trees
          elif n < 55: fill([u], range(f + 1, f + 3 + n % 3), [v], 'chorus'); put(u, f + 3 + n % 3, v, 'flower')
          elif n < 80: put(u, f + 1, v, 'flower')
        elif eight(u, v, r) and not inner:
          t = v if abs(u) == r else u
          post = t % 4 == 0 if m == r else abs(abs(u) - abs(v)) == 1
          if post: fill([u], range(f + 1, f + 8), [v], 'pillar')
          else: put(u, f + 1, v, 'rail'); put(u, f + 7, v, 'purpur')
    if k < 12:
      for a in (-1, 1):
        for u, v in ((4 * a, 4), (4 * a, -4), (0, 9 * a), (9 * a, 0)): put(u, f, v, 'froglight')
      for t in rng(1):
        for h in range(1, 7): sput(g, t, f + h, r, AIR)
      shaft(k, k + 1)
  put(0, fl(11) + 1, -7, 'lectern')      # the rule of the house, on the last floor before the crown
  crown(6, 6, 2, (0, 1))
  for k in range(STOREYS): flight(k, fl(k), range(5, 8) if k < 11 else range(4, 7))
  pit()
  for t in rng(2):
    for h in range(5, 11): put(t, h, 10, AIR)
  for a in (-1, 1):                      # the calyx: four leaves of stone that bend outward under the crown
    for b in (-1, 1):
      for i in range(12):
        c = 8 + round(4 * math.sin(i / 11 * math.pi / 1.6))
        for w in (0, 1) if c > 9 else (0,):
          for (u, v) in ((c, c - w), (c - w, c)):
            if T.get((a * u, 83 + i, b * v)) in (None, AIR): put(a * u, 83 + i, b * v, 'purpur')
      put(a * 11, 95, b * 11, 'rod')

# ---- the stack: twelve houses, each a quarter turn on from the one below ----------------------------------
ROOMS = [                                # u -11 to -5 from left to right, v -1 to 8 from top to bottom
  ('boots and lanterns', '.......|h.h.h..|.......|.......|qq....p|q.....p|.......|b.....q|bb....q|b..*...'),
  ('kitchen',            '.......|k......|k......|k..TT..|p..Tt..|b..TT..|b......|b......|BB.....|BB..*..'),
  ('the long table',     '.......|..h.h..|.TTtTT.|..h.h..|.......|..h.h..|.TTtTT.|....h..|.......|p..*..p'),
  ('eight bunks',        '.......|Uu...uU|.......|Uu...uU|.......|Uu...uU|.......|Uu...uU|.......|pt.*...'),
  ('the children',       '.......|Uu..zzz|....zzz|Uu..zpz|....zzz|Uu.....|.......|B..hT..|B...t..|B..*...'),
  ('the wing maker',     '.......|yy.....|y...TT.|....Tt.|y...TT.|y...h..|.......|qBBB...|q......|...*..p'),
  ('oil and wicks',      '.......|bb..bb.|bb..bb.|.......|bb..bb.|bb..bb.|.......|c......|c......|...*...'),
  ('the school',         '.......|TTT....|.......|h.h.h..|.......|h.h.h..|.......|B.....B|B.....B|B..*..B'),
  ('one who was ill',    '.......|......p|.......|.Uu....|.Uu.h..|.......|...T...|...t...|.......|p..*...'),
  ('two who sang',       '.......|Uu.....|Uu..h..|.......|....T..|p...t..|....h..|.......|BB.....|...*...'),
  ('the watch',          '.......|ht.....|.......|ht.....|.......|.......|...TTT.|...TtT.|...h...|B..*..B'),
  ('empty and swept',       '.......|.......|.......|.......|...e...|.......|.......|.......|p......|.......')]
SIGN = {'.': (), 'T': ('table',), 't': ('table', 'candle'), 'h': ('chair',), 'U': ('pillow',), 'u': ('blanket',),
  'B': ('shelf', 'shelf', 'shelf'), 'c': ('chest',), 'b': ('barrel',), 'p': ('pot',), 'q': ('crate',),
  'Q': ('crate', 'crate'), 'y': ('bale',), 'e': ('lectern',), 'k': ('stove',), 'f': ('brazier',), 'r': ('rail',),
  '~': ('carpet',), 'z': ('rug',), '*': ('rod',), 'n': ('chain', 'chain', 'chain'), 'X': ('chorus', 'chorus', 'flower'),
  'E': ('flower',), 'a': ('anvil',), 'L': ('loom',), 'K': ('table',), 'g': ('chest',), 'C': ('table', 'cake'),
  'l': ('rail', 'lantern'), 'j': ('log', 'log'), 'J': ('log',)}
def stack():
  base(-12, 6, 9)
  mats = ('plank', 'bricks', 'purpur', 'plank', 'dark', 'bricks')
  for k in range(STOREYS):
    f, q, m = fl(k), k % 4, mats[k % 6]
    def w(u, h, v, b): a, c = turn(u, v, q); put(a, f + h, c, turned(b, q))
    for u in range(-12, 7):
      for v in rng(9):
        edge = u in (-12, 6) or abs(v) == 9
        well = max(abs(u), abs(v))
        if well >= 3 or k == 0: w(u, 0, v, 'purpur' if edge else 'log' if m != 'plank' else 'bricks')
        for h in range(1, 8):
          b = AIR
          if edge:
            corner = u in (-12, 6) and abs(v) == 9
            b = 'log' if corner else m
            if u == -12 and v in (-5, -4, 0, 1, 5, 6) and 3 <= h <= 5: b = 'glass'
            if abs(v) == 9 and u in (-9, -8, 0, 1) and 3 <= h <= 5: b = 'glass'
          elif well == 3: b = 'bricks'
          w(u, h, v, b)
        if well >= 3: w(u, 8, v, 'purpur' if edge else 'log')
    for v in rng(1):
      for h in (1, 2, 3): w(-3, h, v, AIR)
    if k == 0:
      for t in rng(1):
        fill([t], range(5, 8), [3], AIR); fill([t], range(5, 8), [-3], AIR); fill([3], range(5, 8), [t], AIR)
    for u in (-3, 3):
      for v in (-3, 3): w(u, 4, v, 'lamp')
    for j, row in enumerate(ROOMS[k][1].split('|')):
      for i, c in enumerate(row):
        for h, b in enumerate(SIGN[c]): w(i - 11, h + 1, j - 1, b)
    if k:                                # the roof of the house below: a ledge on two sides, with its door
      for u in range(-9, 13):
        for v in range(-9, 13):
          if u <= 9 and -6 <= v <= 12 and (v > 9 or u > 6):
            if (v == 12 or u == 9) and abs(u) > 1: w(u, 1, v, 'rail')
      for u in rng(1):
        for h in (1, 2, 3): w(u, h, 9, AIR)
  crown(6, 7, 0, (3, 2))
  for k in range(STOREYS): flight(k, fl(k), range(4, 7), -3)
  pit()
  for t in rng(2):
    for h in range(5, 10): put(t, h, 9, AIR)
  fill([7], range(fl(12) + 1, 115), [-8], 'log'); put(7, 115, -8, 'rod')      # a mast, and a rag on it
  for i in range(1, 6): put(7 - i, 114, -8, 'log'); put(7 - i, 113, -8, 'cloth'); put(7 - i, 112, -8, 'cloth')
BUILD = {'archive': archive, 'fork': fork, 'garden': garden, 'stack': stack}
CUTS = {}                                # name: its cells before it is turned
def raise_towers(names=TOWERS):
  for name in names:
    T.clear(); BUILD[name]()
    CUTS[name] = {p: b for p, b in T.items() if b != 'hole'}
    cx, cz, q = TOWERS[name]
    for (u, h, v), b in CUTS[name].items():
      a, c = turn(u, v, q)
      p = (cx + a, TOP + h, cz + c)
      B[p] = turned(b, q)
def local(name, u, h, v):                # a cell of the plan of a tower in the world
  cx, cz, q = TOWERS[name]
  a, c = turn(u, v, q)
  return cx + a, TOP + h, cz + c
# ---- what stands on the island --------------------------------------------------------------------------------
ARRIVAL = (0, TOP + 9, 118)              # where one comes through the portal, looking north: on a stump, 8 layers up
FOOT = (0, TOP + 1, 112)                 # where he walks on. There is no stair: the first step is a drop
HOME = (0, 129)                          # the exit, behind him; beside it the old gate and that of the harbour
def near(x, z, a, b):                    # the distance of a column from the line between two columns
  dx, dz = b[0] - a[0], b[1] - a[1]
  t = max(0, min(1, ((x - a[0]) * dx + (z - a[1]) * dz) / (dx * dx + dz * dz)))
  return math.hypot(x - a[0] - t * dx, z - a[1] - t * dz)
def front(name, away=0):                 # the column before the foot of the grand stair
  r = {'archive': 11, 'fork': 11, 'garden': 11, 'stack': 9}[name] + 8 + away
  x, _, z = local(name, 0, 0, r)
  return x, z
def gate(x0, y, z0, floor='obsidian'):   # nine cells of End Portal on a floor of five by five
  for x in rng(2):
    for z in rng(2):
      B[(x0 + x, y, z0 + z)] = floor
      if max(abs(x), abs(z)) < 2: B[(x0 + x, y + 1, z0 + z)] = 'portal'
def dress_stage():
  ways = [((0, 0), front(n)) for n in TOWERS] + [((0, 0), (0, 118))]
  for x in rng(80):
    for z in range(-80, 126):
      if (x, TOP, z) in B or crest(x, z) != TOP: continue
      d = min(near(x, z, a, b) for a, b in ways)
      r = math.hypot(x, z)
      if r <= 12.5: B[(x, TOP, z)] = 'bricks' if r > 11 or (x + z) % 2 else 'purpur'
      elif d <= 2.4 and mix(x, z) < 88: B[(x, TOP, z)] = 'bricks'
  for i in range(8):                     # the broken ring round the exit
    a = math.radians(22.5 + 45 * i)
    x, z = round(17 * math.cos(a)), round(17 * math.sin(a))
    for y in range(1, 3 + mix(i, 5) % 7): B[(x, TOP + y, z)] = 'pillar'
  for n, (a, b) in enumerate(ways):      # broken pillars beside the ways: cover
    far = math.dist(a, b)
    e = ((b[0] - a[0]) / far, (b[1] - a[1]) / far)
    for i, t in enumerate(range(26, int(far) - 6, 11)):
      for s in (-1, 1):
        x, z = round(a[0] + e[0] * t - e[1] * 5 * s), round(a[1] + e[1] * t + e[0] * 5 * s)
        if any((x + p, TOP + 1, z + q) in B for p in (0, 1) for q in (0, 1)): continue
        high = 2 + mix(n, i, s) % 6
        for p in (0, 1):
          for q in (0, 1):
            for y in range(1, high + 1 - (mix(p, q, i, n) % 3 if high > 3 else 0)):
              B[(x + p, TOP + y, z + q)] = 'pillar'
        if (i + (s > 0)) % 2 == 0: B[(x, TOP + high + 1, z)] = 'rod'
  for (a, b), inner in (((0, 0), 'crying'), (HOME, 'portal')):      # a gate that has gone out, in the middle, and the
    for x in rng(2):                     # exit as it is today (gen/src/end_exit.rs), behind the arrival
      for z in rng(2):
        B[(a + x, TOP, b + z)] = 'bedrock'
        if abs(x) == abs(z) == 2:
          for k in range(1, 5): B[(a + x, TOP + k, b + z)] = 'bedrock'
        if max(abs(x), abs(z)) < 2: B[(a + x, TOP + 1, b + z)] = inner
  for x in rng(4):                       # the stump of a pier on which he arrives
    for z in rng(4):
      for y in range(1, 8): B[(x, TOP + y, 118 + z)] = 'pillar' if abs(x) == abs(z) == 4 else 'bricks'
      B[(x, TOP + 8, 118 + z)] = 'obsidian'
      if abs(x) == abs(z) == 4: B[(x, TOP + 9, 118 + z)] = 'rod'
  for x, high in ((-7, 17), (7, 13)):    # what is left of an arch behind him
    for y in range(1, high + 1):
      for p in (0, 1):
        for q in (0, 1): B[(x + p, TOP + y, 124 + q)] = 'pillar'
  for i in range(6): B[(-5 + i, TOP + 17, 124)] = 'beam_x'
  gate(12, TOP, 127)                     # to the old arrival platform, where he has been there before
  gate(-12, TOP, 127, 'cloth_mark')      # to the harbour, where he has known its house
  for x, z in ((5, 113), (3, 17)): B[(x, TOP + 1, z)] = 'barrel'     # arrows: at the foot of the stump, in the middle
def stage():
  B.clear(); ROCK[0] = stage_rock
  raise_towers(); dress_stage()

# ---- how a tower and the island go ----------------------------------------------------------------------------
STRONG = FULL - {'glass', 'violet', 'brittle', 'shelf', 'crate', 'bale', 'barrel', 'table'}
PHASE = {'archive': 0.4, 'fork': 1.6, 'garden': 2.9, 'stack': 4.1}
def turned_top(name, u, v, step):        # how high a column stands after the blast (1) and after her six blows (2)
  a, p, n = math.atan2(v, u), PHASE[name], mix(u, v, 77) % 5
  if step == 1: return min(40, 25 + 9 * math.sin(2 * a + p) + 5 * math.sin(5 * a + 2 * p) + n)
  return 6 + 4 * math.sin(3 * a + p) + n
def wreck(name, step):                   # the cells of the plan that still stand and are still held from below
  cells, may, out = CUTS[name], {}, {}
  tops = {(u, v): turned_top(name, u, v, step) for u, v in {(u, v) for u, _, v in cells}}
  for (u, h, v), b in cells.items():
    if h > 60 or b in (AIR, None): continue
    if h > 4 and (h > tops[u, v] or not (b in STRONG or is_up(b)) or (u * u + v * v) / 64 + ((h - 4) / 12) ** 2 < 1):
      continue
    may[(u, h, v)] = 'crying' if b == 'obsidian' and h == 4 and mix(u, v, step) < 25 * step else b
  line = deque(p for p in may if p[1] <= 4)
  out.update((p, may[p]) for p in line)
  while line:
    u, h, v = line.popleft()
    for q in ((u + 1, h, v), (u - 1, h, v), (u, h + 1, v), (u, h - 1, v), (u, h, v + 1), (u, h, v - 1)):
      if q in may and q not in out: out[q] = may[q]; line.append(q)
  for u in rng(24):                      # the rubble round it, thicker near the walls
    for v in rng(24):
      r = math.hypot(u, v)
      if (u, 4, v) in out or r > 23: continue
      high = (3 if r < 17 else 1) * (mix(u, v, 9) < (62 - 2 * r + 12 * step))
      for h in range(1, high + 1 - mix(u, v, 3) % 2):
        out[(u, h, v)] = ('purpur', 'bricks', 'end_stone')[mix(u, h, v) % 3] if name != 'fork' else ('dark',
            'end_stone')[mix(u, h, v) % 2]
  return out
SEEDS = [(0, 0)] + [(round(92 * math.cos(math.radians(45 * i + 9 * (i % 3)))),
    round(92 * math.sin(math.radians(45 * i + 9 * (i % 3))))) for i in range(8)]
def shard(x, z):                         # to which of the nine pieces a column of the island belongs
  a, b = x + 5 * math.sin(z / 7.0), z + 5 * math.sin(x / 9.0)
  return min(range(9), key=lambda i: (a - SEEDS[i][0]) ** 2 + (b - SEEDS[i][1]) ** 2 - (900 if i == 0 else 0))
def flung(w):                            # section 8.3: how far out and down a piece is, w ticks after it lets go
  return 1.8 * (w - 12 + 12 * math.exp(-w / 12)), 0.004 * w * w
def check_pieces():                      # do the pieces miss the harbour and the ship
  home, near = {}, {}
  for x in rng(RIM + 10):
    for z in rng(RIM + 10):
      if crest(x, z) is None: continue
      i = shard(x, z)
      home.setdefault(i, set()).add((x // 16, z // 16))
      near[i] = min(near.get(i, 999), math.hypot(x, z))
  least = min(near[i] for i in range(1, 9))
  print('  chunks of each piece', [len(home[i]) for i in range(9)])
  print('  its nearest column to the middle', [round(near[i]) for i in range(9)])
  for w in (0, 40, 80, 90, 120, 160, 220):
    out, down = flung(w)
    print(f'  {w} ticks after it lets go: {out:.0f} out and {down:.0f} down;',
        f'its lowest stone at layer {158 - 1.1 * down:.0f},',
        f'its nearest {least + out:.0f} from the middle')
def check_wreck():
  for name in TOWERS:
    whole = {p for p, b in CUTS[name].items() if b not in (AIR, None)}
    one, two = wreck(name, 1), wreck(name, 2)
    up = [p for p in whole if p[1] > 40]
    blows = [0] * 6
    for p in one:
      if p not in two: blows[int((math.atan2(p[2], p[0]) + math.pi) / math.tau * 5.999)] += 1
    print(f'{name}: whole {len(whole)}, of it over 40 layers up {len(up)}; after the blast {len(one)}, highest',
        f'{max(p[1] for p in one)};',
          f'after her blows {len(two)}, highest {max(p[1] for p in two)}; blocks that each blow takes {blows}')
  cx = {n: {(p[0] // 16, p[1] // 16, p[2] // 16) for p in (local(n, *c) for c, b in CUTS[n].items() if b != AIR)}
      for n in TOWERS}
  print('sections of a tower', {n: len(c) for n, c in cx.items()})
  size, chunks, secs, deep = [0] * 9, set(), set(), 999
  for x in rng(RIM + 10):
    for z in rng(RIM + 10):
      hi = crest(x, z)
      if hi is None: continue
      lo = belly(x, z); deep = min(deep, lo)
      size[shard(x, z)] += hi - lo + 1; chunks.add((x // 16, z // 16))
      for y in range(lo // 16, hi // 16 + 1): secs.add((x // 16, y, z // 16))
  cols = {(x, z) for x in rng(146) for z in rng(146) if crest(x, z) is not None} | {(p[0], p[2]) for p in B}
  lit = {((x + a) // 16, (z + b) // 16) for x, z in cols for a in (-15, 0, 15) for b in (-15, 0, 15)}
  print('island: blocks', sum(size), 'lowest layer', deep, 'chunks', len(chunks), 'and with those 15 blocks round it',
      len(lit), 'sections', len(secs), 'the nine pieces', size)

# ---- the checks of the stage ----------------------------------------------------------------------------------
EYE = 1.62
def eye(p): return (p[0] + 0.5, p[1] + EYE, p[2] + 0.5)
def crystal(name):                  # points in the box of the crystal, 3 by 3 by 4 cells over the glass
  x, y, z = local(name, 0, CROWN + 1, 0)
  return [(x + 0.5 + a, y + b, z + 0.5 + c) for a in (-1.4, -0.7, 0, 0.7, 1.4) for c in (-1.4, -0.7, 0, 0.7, 1.4)
      for b in (0.3, 1.2, 2.1, 3.0, 3.9)]
LOOPS = {'inner': (52, TOP + 70), 'outer': (124, TOP + 88)}
def loop(which, n=24):
  r, y = LOOPS[which]
  return [(r * math.cos(math.tau * i / n), y, r * math.sin(math.tau * i / n)) for i in range(n)]
def check_stage():
  import time
  ends = landings()
  print('stairs: least free cells at a foot or a head', ends[0][0], '; cells counted', len(ends))
  start = FOOT                           # from the stump one gets there by a drop and not on foot, and never back up
  assert FOOT in walk(ARRIVAL, True) and FOOT not in walk(ARRIVAL) and ARRIVAL not in walk(FOOT)
  seen = walk(start)
  leaps = walk(start, True)
  got = light(B)
  for name in TOWERS:
    way = path(seen, local(name, 0, CROWN + 1, 3)) if local(name, 0, CROWN + 1, 3) in seen else None
    goals = {f'storey {k}': [p for p in ((local(name, u, fl(k) + 1, v)) for u in rng(13) for v in rng(13))
        if p in seen] for k in range(13)}
    missing = [k for k, c in goals.items() if not c]
    print(f'{name}: rim of the glass', f'{len(way) - 1} steps from the arrival' if way else 'NOT REACHED',
        '; storeys not reached', missing)
    door = local(name, 0, 5, 10 if name == 'garden' else 9 if name == 'stack' else 8 if name == 'fork' else 11)
    inside = path(seen, local(name, 0, CROWN + 1, 3)) if way else []
    inside = [p for p in inside if math.dist(p[::2], local(name, 0, 0, 0)[::2]) < 13 and p[1] > TOP + 4]
    lows = [got.get(p, 0) for p in inside]
    print('  from the door to the glass', len(inside), 'steps; light on the way least', min(lows, default=0), 'mean',
        round(sum(lows) / max(1, len(lows)), 1))
    pit = local(name, 0, 5, 0)
    out = walk(pit)
    away = [p for p in out if math.dist(p, pit) > 40]
    print('  from the obsidian floor to 40 blocks away', min((len(path(out, p)) - 1 for p in away), default=None),
        'steps')
    cells = [(cx, y, cz)
        for (cx, y, cz) in {(p[0], p[1] + 1, p[2]) for p, b in B.items() if b not in FREE
            and math.dist(p[::2], pit[::2]) < 23}
             if y > TOP and roomy(cx, y, cz)]
    shut = set(traps(cells, [start]))
    bad = [q for p in cells if p not in shut for q in steps_of(p, True) if q in shut]
    print('  cells to stand on', len(cells), '; traps', len(bad), sorted(bad)[:4],
        '; closed pockets that nothing leads into', len(shut))
    solid = sum(b not in (AIR, None) for b in CUTS[name].values())
    lost = [p for p in leaps if p not in seen and math.dist(p[::2], pit[::2]) < 23]
    print('  blocks', solid, '; places reached only by a fall', len(lost))
    print('  the crystal seen from the arrival', round(100 * sum(sees(eye(ARRIVAL), c) for c in crystal(name)) / 125),
        '%, from the middle',
          round(100 * sum(sees((6.5, TOP + 1 + EYE, 6.5 if pit[2] < 0 else -6.5), c)
              for c in crystal(name)) / 125), '%')
    for which in LOOPS:
      views = []
      for k in range(1, 13):
        eyes = [p for p in goals[f'storey {k}'] if (p[0] * 7 + p[2] * 3) % 5 == 0]
        n = sum(any(sees(eye(p), g) for g in loop(which)) for p in eyes)
        views.append(round(100 * n / max(1, len(eyes))))
      print(f'  {which} circle: of 100 places on storeys 1 to 12 so many see her', views)
  rim = (0.5, TOP + 1 + EYE, -(RIM + wobble(0, -RIM)) + 0.6)

# ==== the harbour ============================================================================================
G = 72                                   # its top layer, as today (gen/src/harbour.rs)
MOLES = {'light': (-79, 79), 'boats': (79, 79), 'yard': (79, -79), 'stones': (-79, -79)}
def paved(x, z):                         # what is End Stone Bricks today (gen/src/harbour_plan.rs)
  return max(abs(x), abs(z)) == 64 or -12 <= x <= 14 and -11 <= z <= 13 or abs(x) <= 1 or abs(z) <= 1
def harbour_rock(x, y, z):
  if y > G or y < G - 24: return None
  e = 64 - max(abs(x), abs(z))
  if e >= 0:
    if y > G - min(24, 3 + e // 2): return 'bricks' if y == G and paved(x, z) else 'end_stone'
  for cx, cz in MOLES.values():
    a, b = abs(x - cx), abs(z - cz)
    e = min(22 - a, 22 - b, 36 - a - b)
    if e >= 0 and y > G - 9 - e // 2: return 'bricks' if e == 0 and y == G else 'end_stone'
  return None
def way(x0, x1, z0, z1):                 # a worn pavement; it lies on bare End Stone only
  for x in range(x0, x1 + 1):
    for z in range(z0, z1 + 1):
      if at((x, G, z)) == 'end_stone' and mix(x, z) < 86: B[(x, G, z)] = 'bricks'
def draw(x0, y, z0, rows, wall='bricks', high=4, floor='bricks', mark=None):
  """Sets a drawn storey: `y` is its floor layer, `high` the layers of its walls."""
  for j, row in enumerate(rows):
    assert len(row) == len(rows[0]), row
    for i, c in enumerate(row):
      x, z = x0 + i, z0 + j
      if c == ' ': continue
      if c not in 'o/': B[(x, y, z)] = floor
      if c == 'o': B[(x, y, z)] = AIR
      for h in range(1, high + 1): B[(x, y + h, z)] = AIR
      w = {'#': [wall] * high, 'I': ['pillar'] * high, 'W': [wall] + ['glass'] * (high - 2) + [wall],
           'D': [AIR] * 3 + [wall] * (high - 3), 'O': [AIR] * (high - 1) + ['beam_x'],
           'd': ['door', 'door'] + [wall] * (high - 2), '-': ['rail']}.get(c)
      if c in SIGN: w = SIGN[c]
      for h, b in enumerate(w or ()): B[(x, y + 1 + h, z)] = b
      if c in '12345':
        n = int(c)
        d = next(d for d, (a, b) in DIR.items() if 0 <= j + b < len(rows)
            and rows[j + b][i + a] in (str(n + 1), str(n - 1))
                 and (rows[j + b][i + a] == str(n + 1)))if n < 5 else next(k for k, (a,
                     b) in DIR.items() if rows[j - b][i - a] == '4')
        B[(x, y + n, z)] = 'up_' + d
        if n > 1: B[(x, y + n - 1, z)] = wall
# rises one layer for every two rows, from `y` on
def roof(x0, x1, z0, z1, y, b='roof', along='x', gable='bricks'):
  for x in range(x0, x1 + 1):
    for z in range(z0, z1 + 1):
      n = min(z - z0, z1 - z) if along == 'x' else min(x - x0, x1 - x)
      top = y + n // 2
      ends = x in (x0, x1) if along == 'x' else z in (z0, z1)
      for h in range(y, top): B[(x, h, z)] = gable if ends else AIR
      B[(x, top, z)] = b
HOUSE = ['###WWWWWWWW##WWWWW#', '#BB..p....BB#....p#', '#...........#.www.#', '#...~~~~~...#.www.#',
         'f...~~~~~...D.www.#', '#.h.~~~~~...#.www.#', '#.h.~~~~~...#.....#', '#...........#######',
         '#..h.h.......g...p#', '#..TCT............#', '#..h.h..........uUW', '#................n#',
         '#kKk.c....e.e.e..l#', '####WW##d##WW######']
def old_harbour():                       # what lies there today: house, porch, posts, piers
  draw(-8, G, -7, [r.replace('w', '.').replace('n', 'l').replace('f', '#') for r in HOUSE], 'spruce', 4, 'oak')
  for x in (14, 15, 16):
    for z in range(2, 6): B[(x - 8, G, z - 7)] = 'water'
  B[(-8, G + 1, -3)] = 'brazier'
  for z in range(14):
    for x in range(19):
      bath = 13 <= x <= 17 and 1 <= z <= 6
      top = 5 if bath else 5 + min(z, 13 - z) // 2
      for y in range(5, top): B[(x - 8, G + y, z - 7)] = 'spruce' if HOUSE[z][x] in '#WfDd' else AIR
      B[(x - 8, G + top, z - 7)] = 'glass' if bath else 'roof'
  for x in range(-2, 3):
    for z in range(7, 10): B[(x, G, z)] = 'bricks'
  for x in (-2, 2): B[(x, G + 1, 9)] = 'rail'; B[(x, G + 2, 9)] = 'lantern'
  for q in range(4):
    for a, b in ((28, 2), (48, -2)):     # the posts beside the paths
      x, z = turn(-b, a, q)
      B[(x, G + 1, z)] = 'purpur'; B[(x, G + 2, z)] = 'rod'
    for z in range(64, 105):             # the four piers
      for x in rng(3):
        p = turn(x, z, q)
        B[(p[0], G, p[1])] = 'purpur' if abs(x) == 3 else 'bricks'
        if (z - 108) % 6 == 0 and abs(x) == 3:
          B[(p[0], G + 1, p[1])] = 'purpur'; B[(p[0], G + 2, p[1])] = 'rod'
CLOTH = (-16, 44)                        # where he comes down
OFFICE = ['####WWW#WWW##', '#...12345...#', '#...12345...#', '#...........#', 'W.Th......BB#', 'W.TT........D',
          'W.Th........D', '#...........D', '#.qq......p.#', '#.qJ..*...Bk#', '####WW###WW##']
LOOKOUT = ['####WWW#WWW##', '#....ooo/...#', '#....ooo/...#', 'W...----....W', 'W.BB........W', '#.B...TTT...#',
           'W.....TtT.e.W', 'W.....hhh...W', '#.uU......p.#', '#.........*.#', '##WWWWWWWWW##']
HALL = ['####WW###WWW###WW####', '#...................#', '#.hhhhhhh...hhhhhhh.#', '#...................#',
        '#.hhhhhhh...hhhhhhh.#', 'D...................#', 'D...................W', 'D.........*.........W',
        'D...................#', '#.hhhhhhh...hhhhhhh.#', '#...................#', '#.hhhhhh.h..hhhhhhh.#',
        '#p.................q#', '#....~~~~~~~~~...qqq#', '####WWWDDDDDDDWWW####']
BAGGAGE = ['#####WW#####WW#####WW#######', '#..........................#', '#.qQq..qQq..QqQ..qQq..Qqb..#',
           '#.QqQ..QQq..qQq..Qqq..qQb..#', '#.qQq..qQQ..QqQ..QQq..Qqq..#', '#..........................#',
           'D...........*.......*......#', 'D..........................W', 'D..........................W',
           'D...........*..............#', '#..........................#', '#.QqQ..qQq..Qqq..p......h..#',
           '#.qQQ..Qqq..qQQ.......pT...#', '#.QqQ..qQq..QQq......k.t...#', '######OOOOO####WWW##########']
LOFT = ['####WWW#####WWW####', '#..yy...yy...yy...#', '#..yy...yy...yy...#', '#.................#',
    '#..n..n..n..n..n..#',
        'W.................W', 'W..TTTTTTTTTTTTT..W', '#..TtTTTTTTTTTtT..#', '#..h...h...h...h..#',
        '#.................#',
        'D......*...*......#', 'D.................W', 'D.................W', '#.................#',
        '#..L..L..L..L..L..#',
        '#..h..h..h..h..h..#', 'W.................W', 'W..JJJJJJJJJJJJ...W', '#..JJJJJJJJJJJJ...#',
        '#.................#',
        '#.BBB..c....yyyy..#', '#.BBB.......yyyy..#', '######WWW#WWW######']
COTTAGES = [['###WW####', '#UU.BB.k#', '#uu....k#', 'W.......#', 'W..Th...#', '#..T..p.#', '#..*....#', '###DD####'],
            ['###WW####', '#Uu...kk#', '#......b#', 'W..zzz..#', 'W..zpz..#', '#Uu..T..#', '#...*..c#', '###DD####'],
            ['###WW####', '#.......#', '#.......#', 'W.......#', 'W....h..#', '#.......#', '#p......#', '###DD####']]
YARD = ['####WWW####', '#Jy.....kk#', '#J......kk#', 'W..TTTT...#', 'W..TtTT...#', '#...h.....#', '#.*.....qq#',
    '###DDDD####']
def lighthouse(cx, cz):
  for k in range(8):                     # seven storeys of five layers, and the room of the light
    f = G + 5 * k
    for u in rng(6):
      for v in rng(6):
        m = max(abs(u), abs(v))
        if m == 6 and abs(u) == abs(v): continue
        if m == 6 or m <= 5: B[(cx + u, f, cz + v)] = 'purpur' if m == 6 else 'bricks'
        for h in range(1, 5 if k < 7 else 9):
          b = AIR
          if m == 6:
            t = v if abs(u) == 6 else u
            b = 'glass' if k == 7 or t in (-1, 0, 1) and h in (2, 3) and k % 2 == (abs(u) == 6) else 'bricks'
            if abs(t) == 5: b = 'pillar'
          elif m <= 1: b = 'purpur' if k < 7 or h < 5 else 'lamp' if h < 8 else AIR
          B[(cx + u, f + h, cz + v)] = b
    if k < 7:
      for u, v in ((1, 0), (-1, 0)): B[(cx + u, f + 3, cz + v)] = 'lamp'
  for k in range(7):                     # five steps on each side, three free cells at both ends
    s, f = (k + 1) % 4, G + 5 * k
    for i in range(5):
      for r in (4, 5):
        u, v = side(s, i - 2, r)
        for h in range(2, 5): B[(cx + u, f + i + h, cz + v)] = AIR
        B[(cx + u, f + i + 1, cz + v)] = 'up_' + SIDE[s][0]
        if i: B[(cx + u, f + i, cz + v)] = 'purpur'
  f = G + 35
  for u in rng(8):                       # the walk round the light
    for v in rng(8):
      m = max(abs(u), abs(v))
      if m >= 7: B[(cx + u, f, cz + v)] = 'purpur'
      if m == 8: B[(cx + u, f + 1, cz + v)] = 'bars'
      if m == 6 and abs(u) == 6 == abs(v): B[(cx + u, f, cz + v)] = 'purpur'
      for i in range(4):
        if m <= 6 - 2 * i: B[(cx + u, f + 9 + i, cz + v)] = 'purpur' if i % 2 == 0 else 'bricks'
  B[(cx, f + 13, cz)] = 'rod'
  for t in (-1, 0, 1):
    for h in (1, 2, 3): B[(cx + 6, f + h, cz + t)] = AIR; B[(cx + t, G + h, cz - 6)] = AIR
  B[(cx - 3, G + 1, cz + 2)] = 'table'; B[(cx - 3, G + 1, cz + 3)] = 'chair'; B[(cx - 2, G + 1, cz + 3)] = 'barrel'
def crane(x, z, reach):                  # a post, a jib over the edge, a chain and what hangs on it
  for y in range(1, 15): B[(x, G + y, z)] = 'pillar'
  for i in range(-5, reach + 1): B[(x, G + 15, z + i)] = 'beam_z'
  B[(x, G + 16, z)] = 'rod'
  for i in range(1, 5): B[(x, G + 15 - i, z + i)] = 'log'
  for y in (13, 14): B[(x, G + y, z - 5)] = 'obsidian'
  for y in range(6, 15): B[(x, G + y, z + reach)] = 'chain'
  for y in (4, 5):
    for a in (0, 1):
      for b in (0, 1): B[(x + a, G + y, z + reach + b)] = 'crate'
  for a in (-1, 1): B[(x + a, G + 1, z)] = 'crate'
def skeleton(x0, z, n=34):               # a small ship that nobody finished: keel, ribs, a stern that is planked
  for i in range(n):
    w = 6 * math.sin(math.pi * (i + 3) / (n + 5)) ** 0.6
    B[(x0 + i, G + 1, z)] = 'log'
    for y in range(1, 9):
      a = round(w * min(1, (y / 5) ** 0.6))
      if i % 4 == 0 or i < 11 and y < 7:
        for c in (-a, a): B[(x0 + i, G + y, z + c)] = 'log' if i % 4 == 0 else 'plank'
      if i < 11 and y == 1:
        for c in rng(max(0, a - 1)): B[(x0 + i, G + 1, z + c)] = 'plank'
  for y in range(1, 11): B[(x0 + n - 1, G + y, z)] = 'log'
  for i in range(0, n, 4):
    if i >= 12: B[(x0 + i, G + 9, z - 1)] = B[(x0 + i, G + 9, z)] = B[(x0 + i, G + 9, z + 1)] = 'beam_z'
STONES = [(-79 + round(13 * math.cos(math.radians(150 + 20 * i))),
    -79 + round(13 * math.sin(math.radians(150 + 20 * i)))) for i in range(12)]
GATE, BELL, LAMP = (20, -44), (5, G + 3, 61), (-79, G + 41, 79)
GATES, OLD_GATES = (GATE, (-20, -44), (40, -20)), ((36, -44), (-36, -44), (54, -30))   # the first free one of three
def fill_up(x, y0, y1, z, b='pillar'):
  for y in range(y0, y1 + 1): B[(x, y, z)] = b
def new_harbour():
  way(-56, 56, 58, 63); way(-33, -2, 30, 32); way(-6, -2, 43, 45); way(-42, -40, 38, 57); way(-41, -28, 43, 45)
  way(2, 7, 48, 50); way(28, 34, 44, 47); way(2, 42, 18, 20); way(-58, -2, -25, -23); way(2, 26, -46, -42)
  for a, b in ((-1, 1), (1, 1), (1, -1), (-1, -1)):
    for i in range(44, 74):
      for j in rng(2):
        if at((a * i, G, b * i + j)) == 'end_stone' and mix(i, j) < 86: B[(a * i, G, b * i + j)] = 'bricks'
  cx, cz = CLOTH
  for x in rng(12):
    for z in rng(12):
      r = math.hypot(x, z)
      if r <= 9.6: B[(cx + x, G, cz + z)] = 'cloth_mark' if r <= 1.6 or 6 <= r < 7.4 else 'cloth'
      elif r <= 10.8: B[(cx + x, G, cz + z)] = 'purpur'
  for i in range(8):
    x, z = cx + round(11.6 * math.cos(math.tau * i / 8)), cz + round(11.6 * math.sin(math.tau * i / 8))
    B[(x, G + 1, z)] = 'purpur'
    if i != 2: B[(x, G + 2, z)] = 'rod'  # the southern post bears no light: one day the egg stands on it
  draw(-46, G, 26, OFFICE, 'bricks', 4); draw(-46, G + 5, 26, LOOKOUT, 'purpur', 4, 'log')
  roof(-46, -34, 26, 36, G + 10)
  draw(7, G, 42, HALL, 'bricks', 5, 'purpur'); roof(7, 27, 42, 56, G + 6)
  draw(34, G, 38, BAGGAGE, 'bricks', 6); roof(34, 61, 38, 52, G + 7)
  draw(42, G, 8, LOFT, 'purpur', 6, 'log'); roof(42, 60, 8, 30, G + 7, 'roof', 'z')
  for n, rows in enumerate(COTTAGES):
    draw(-56 + 13 * n, G, -34, rows, 'bricks', 4, 'log'); roof(-56 + 13 * n, -48 + 13 * n, -34, -27, G + 5)
  draw(42, G, -58, YARD, 'purpur', 4, 'log'); roof(42, 52, -58, -51, G + 5)
  for x0, z0, x1, z1 in ((7, 42, 27, 56), (34, 38, 61, 52), (42, 8, 60, 30)):       # lamps under the big roofs
    for x in range(x0 + 5, x1 - 3, 7):
      for z in range(z0 + 4, z1 - 2, 6):
        B[(x, G + 5 + (x0 > 7), z)] = 'lamp'
  lighthouse(*MOLES['light'])
  crane(-42, 60, 5); crane(31, 60, 5); crane(68, -62, 6)
  skeleton(64, -80)
  for x, z in ((74, -68), (75, -68), (75, -69), (80, -67)): B[(x, G + 1, z)] = 'bale'
  for x, z in STONES: B[(x, G + 1, z)] = B[(x, G + 2, z)] = 'purpur'; B[(x, G + 3, z)] = 'candle'
  B[(STONES[-1][0], G + 3, STONES[-1][1])] = 'candle_dead'
  for i in range(3): B[(-78 + i, G + 1, -76)] = 'chair'
  gx, gz = GATE                          # the exit, by the plan of today, and where later comers stand
  for x in rng(7):
    for z in rng(7):
      if math.hypot(x, z) < 7.4: B[(gx + x, G, gz + z)] = 'bricks'
  for x in rng(2):
    for z in rng(2):
      B[(gx + x, G, gz + z)] = 'bedrock'
      if abs(x) == abs(z) == 2:
        for y in range(1, 5): B[(gx + x, G + y, gz + z)] = 'bedrock'
      elif max(abs(x), abs(z)) < 2: B[(gx + x, G + 1, gz + z)] = 'portal'
  gate(OLD_GATES[0][0], G, OLD_GATES[0][1])                  # and beside it the way to the old island
  way(27, 33, -45, -43)
  for x in (4, 6): fill_up(x, G + 1, G + 3, 61)
  for x in (4, 5, 6): B[(x, G + 4, 61)] = 'beam_x'
  B[BELL] = 'bell'
  for x in range(-58, -33, 6):           # the orchard, gone wild
    for z in (-14, -9, -4, 5, 10, 15):
      n = mix(x, z)
      for a in (0, 1): B[(x + a, G, z)] = 'end_stone'
      if n < 75:
        for y in range(1, 3 + n % 3): B[(x, G + y, z)] = 'chorus'
        B[(x, G + 3 + n % 3, z)] = 'flower'
      if n % 5 == 0: B[(x + 1, G + 1, z)] = 'flower'
  for x in range(86, 102):               # the low quay of the boats, six layers down
    for z in range(70, 87):
      if harbour_rock(x, G, z) is None: continue
      for y in range(G - 5, G + 1): B[(x, y, z)] = AIR
      B[(x, G - 6, z)] = 'bricks'
  for i in range(6):
    for z in range(76, 81):
      for y in range(G - 6, G - i): B[(85 + i, y, z)] = 'bricks'
      B[(85 + i, G - i, z)] = 'up_w'
      for y in range(G - i + 1, G + 4): B[(85 + i, y, z)] = AIR
  for z in range(70, 87):
    if z not in (73, 78, 83) and harbour_rock(101, G, z): B[(101, G - 5, z)] = 'rail'
  for z in (71, 75, 81, 85): B[(100, G - 5, z)] = 'purpur'; B[(100, G - 4, z)] = 'rod'
  for z0 in (73, 83):                    # two boats; the third place is empty
    for i in range(9):
      w = 2 if 1 < i < 7 else 1
      for c in rng(w):
        B[(103 + i, G - 6, z0 + c)] = 'plank'
        if abs(c) == w and not (i == 1 and c == 0): B[(103 + i, G - 5, z0 + c)] = 'log'
    B[(102, G - 6, z0)] = 'plank'
  B[(102, G - 6, 78)] = 'plank'; B[(102, G - 7, 78)] = B[(102, G - 8, 78)] = 'chain'
  for q, (cx, cz) in enumerate(((-79, 79), (79, 79), (79, -79), (-79, -79))):          # lamps along the moles
    for a, b in ((-20, 0), (20, 0), (0, -20), (0, 20), (-13, -13), (13, 13), (-13, 13), (13, -13)):
      p = (cx + a, G + 1, cz + b)
      if at((p[0], G, p[2])) in FULL and roomy(*p): B[p] = 'purpur'; B[(p[0], G + 2, p[2])] = 'rod'
  for x, z in ((-52, 60), (-22, 60), (18, 60), (46, 60), (-30, 36), (30, 34), (62, 34), (38, 20), (62, 20),
      (-30, -24), (-45, -24),
               (-58, -24), (28, -48), (56, -48), (-60, 60), (58, 58), (58, -58), (-58, -58), (-40, 0), (40, 2), (12,
                   30), (-12, 28), (80, -76), (-81, -76), (-48, 40)):
    if roomy(x, G + 1, z): B[(x, G + 1, z)] = 'rail'; B[(x, G + 2, z)] = 'lantern'
def moor(program):                       # the true ship at the south quay, from section 19 of docs/end_ship_design.md
  ns = {}
  exec(program, ns)
  for (x, y, z), b in ns['B'].items():
    if z < -6: continue
    p = (x - 36, y + 52, z + 108)
    B[p] = AIR if b == 'air' else 'carpet' if b in ('runner',
        'rug') else b if b in GLOW or b == 'glass' else 'rod' if b == 'end_rod' else 'ship'
def harbour(program=None):
  B.clear(); ROCK[0] = harbour_rock
  new_harbour(); old_harbour()
  if program: moor(program)

# ---- the checks of the harbour --------------------------------------------------------------------------------
LANDING = (CLOTH[0], G + 1, CLOTH[1])
PLACES = {'south pier, head': (0, G + 1, 66), 'aboard': (0, G + 1, 112), 'house, door': (0, G + 1, 8),
    'office': (-37, G + 1, 32),
  'the log': (-36, G + 6, 33), 'waiting hall': (17, G + 1, 47), 'baggage shed': (40, G + 1, 45),
  'cloth loft': (50, G + 1, 19),
  'first cottage': (-52, G + 1, -28), 'second cottage': (-40, G + 1, -28), 'third cottage': (-26, G + 1, -28),
  'yard shed': (47, G + 1, -52),
  'under the ribs': (85, G + 1, -76), 'the stones': (-78, G + 1, -78), 'gate court': (20, G + 1, -38),
  'lighthouse, foot': (-79, G + 1, 75),
  'lighthouse, light': (-76, G + 36, 79), 'the walk round it': (-72, G + 36, 79), 'low quay': (95, G - 5, 78),
  'a boat': (106, G - 5, 73),
  'west pier': (-100, G + 1, 0), 'north pier': (0, G + 1, -100), 'east pier': (100, G + 1, 0),
  'orchard': (-50, G + 1, 2)}
def old_cells():                         # the harbour of today, land and all, as far as it is no bare ground
  B.clear(); ROCK[0] = lambda x, y, z: None
  old_harbour()
  old = dict(B)
  for x in rng(64):
    for z in rng(64):
      if paved(x, z): old.setdefault((x, G, z), 'bricks')
  return old
def check_harbour(program):
  old = old_cells()
  harbour()
  clash = [p for p, b in old.items() if at(p) != b]
  print('  cells of today that the plan changes', len(clash), sorted(clash)[:4])
  print('  blocks', sum(b != AIR for b in B.values()) - len(old), 'new over the ground;', 'the moles',
        sum(harbour_rock(x, y, z) is not None for x in rng(102) for z in rng(102) if max(abs(x), abs(z)) > 64
            for y in range(G - 24, G + 1)))
  ends = landings()
  print('stairs: least free cells at a foot or a head', ends[0], '; cells counted', len(ends))
  seen, got = walk(LANDING, low=G - 40), light(B)
  for name, p in PLACES.items():
    if name != 'aboard':
      print(f'  {name:20}', f'{len(path(seen, p)) - 1} steps from the cloth, light {got.get(p, 0)}'
          if p in seen else 'NOT REACHED')
  cells = [q for q in {(p[0], p[1] + 1, p[2]) for p, b in B.items() if b not in FREE} if q[1] < G + 60 and roomy(*q)]
  shut = set(traps(cells, [LANDING], G - 40))
  bad = {q for p in cells if p not in shut for q in steps_of(p, True, G - 40) if q in shut}
  print('  cells to stand on', len(cells), '; traps', len(bad), sorted(bad), '; closed pockets', len(shut))
  floor = [p for p in seen if p[1] == G + 1 and max(abs(p[0]), abs(p[2])) <= 101]
  print('  ground on foot', len(floor), 'cells, without lamp light',
      round(100 * sum(got.get(p, 0) == 0 for p in floor) / len(floor)), '%')
  for r, spots in ((7, GATES), (2, OLD_GATES)):              # the other places of the gates are bare ground
    for x, z in spots[1:]:
      free = [at((x + a, G, z + b)) in ('end_stone', 'bricks') and all(at((x + a, G + y, z + b)) in (AIR, None)
          for y in range(1, 6)) for a in rng(r) for b in rng(r)]
      print('  a gate at', (x, z), 'has bare ground under it' if all(free) else 'IS TAKEN')
  moor(program)
  seen = walk(LANDING, low=G - 40)
  print('  aboard: her deck', len(path(seen, PLACES['aboard'])) - 1 if PLACES['aboard'] in seen else 'NOT REACHED',
      'steps from the cloth')
  masts = [(x + 0.5, y + 0.5, 124.5) for x, top in ((8, 110), (38, 126), (56, 116)) for y in range(76, top, 4)]
  castle = [(x + 0.5, y + 0.5, 107.9) for x in range(66, 100, 4) for y in range(75, 86, 3)]
  stern = [(x + 0.5, y + 0.5, 107.9) for x in range(-34, -16, 4) for y in range(73, 80, 3)]
  lamp = [(-78.5 + 1.4 * a, G + y, 79.5 + 1.4 * b) for a in (-1, 1) for b in (-1, 1) for y in (40.5, 41.5, 42.5)]
  for name, p in (('the cloth', LANDING), ('the gate court', (20, G + 1, -37)),
      ('the door of the house', (0, G + 1, 10)),
                  ('the window of the log', (-40, G + 6, 35)), ('the deck', (0, G + 1, 112))):
    e = eye(p)
    far = lambda goals, more=(): round(100 * sum(sees(e, g, CLEAR | set(more)) for g in goals) / len(goals))
    print(f'  from {name} one sees of the masts {far(masts, ["ship"])} %, of her stern {far(stern)} %,',
        f'of her castle {far(castle)} %,',
        'of the light',
          far(lamp, ['lamp']), '%')
def check_depth():                       # what who sneaks out over the edge of the stage sees of the harbour under it
  harbour()
  lamps = [p for p, b in B.items() if b in GLOW and roomy(p[0], p[1] + 1, p[2], 3)]
  for name, a in (('north', -90), ('north east', -45), ('east', 0), ('south east', 45), ('south', 90),
      ('south west', 135), ('west', 180)):
    c, d = math.cos(math.radians(a)), math.sin(math.radians(a))
    r = 200.0
    while crest(math.floor(r * c), math.floor(r * d)) is None: r -= 0.1
    e = ((r + 0.4) * c, crest(math.floor(r * c), math.floor(r * d)) + 1 + EYE, (r + 0.4) * d)
    n = 0
    for p in lamps:
      g, far = (p[0] + 0.5, p[1] + 1.2, p[2] + 0.5), math.dist(e, p)
      n += all(stage_rock(*(math.floor(e[i] + (g[i] - e[i]) * t / far / 4) for i in range(3))) is None
          for t in range(1, int(4 * far)))
    print(f'  in the {name}: {n} of {len(lamps)} lamps')

# ==== the drawings and the times =============================================================================
INK = {AIR: '.', None: ' ', 'purpur': '#', 'bricks': '=', 'pillar': 'I', 'beam_x': '-', 'beam_z': '-',
    'end_stone': 'k', 'glass': 'g',
  'violet': 'x', 'brittle': 'V', 'lamp': 'L', 'froglight': 'L', 'rail': 'r', 'rail_dark': 'r', 'bars': 'r',
  'rod': '*', 'lantern': '*', 'shelf': 'B',
  'dark': '%', 'dark_edge': 'N', 'obsidian': 'O', 'crying': 'o', 'chorus': 'C', 'flower': 'f', 'plank': 'P',
  'log': 'l', 'cloth': 'w', 'cloth_mark': 'm',
  'spruce': 'P', 'oak': 'P', 'roof': 'A', 'crate': 'q', 'bale': 'y', 'barrel': 'b', 'chest': 'c', 'table': 'T',
  'chair': 'h', 'pot': 'p',
  'lectern': 'e', 'stove': 'v', 'pillow': 'U', 'blanket': 'u', 'candle': 't', 'candle_dead': 't', 'rug': 'z',
  'carpet': '~', 'bedrock': 'K',
  'portal': '@', 'bell': '!', 'chain': ':',
  'water': '~', 'loom': 'l', 'brazier': 'f', 'door': 'd', 'ship': 'S', 'anvil': 'a',
  'bed_foot': 'u', 'cake': 'c'}
ARROW = {'e': '>', 'w': '<', 's': 'v', 'n': '^'}
def ink(b): return ARROW[b[3]] if is_up(b) else INK.get(b, '?')
def beside(*blocks, gap=3):              # drawings of the same height side by side
  wide = [max(len(r) for r in b) for b in blocks]
  return [(' ' * gap).join((b[i] if i < len(b) else '').ljust(w) for b, w in zip(blocks, wide)).rstrip()
      for i in range(max(map(len, blocks)))]
def storey_plan(name, k):                # what one sees looking down on the floor of storey k, cut off at the eyes
  c, f = CUTS[name], fl(k)
  us, vs = range(-15, 16), range(-15, 19 if k == 0 else 16)
  rows = [f'{name}, storey {k}']
  for v in vs:
    row = ''
    for u in us:
      col = [c.get((u, f + h, v)) for h in (2, 1, 0)]
      top = next((b for b in col if b not in (AIR, None)), None)
      if top is None and k == 0: top = next((b for h in (3, 2, 1) for b in [c.get((u, h, v))] if is_up(b)), None)
      if top is None:
        row += ' ' if col[2] is None and (u, f, v) not in c else 'o' if max(abs(u), abs(v)) < 12 else ' '
      elif top == col[2] and top in ('bricks', 'purpur', 'dark', 'log', 'end_stone', 'beam_x'):
        row += ',' if top == 'end_stone' else '.'
      else: row += ink(top)
    rows.append(row)
  while not rows[-1].strip(): rows.pop()
  return rows
def outside(cells, us=range(-15, 16), hs=range(120, 0, -1), vs=range(24, -25, -1)):       # seen from the south
  return [''.join(next((ink(cells[u, h, v]) for v in vs if cells.get((u, h, v)) not in (AIR, None)), ' ')
      for u in us) for h in hs]
def cut(name, v=0, us=range(-15, 16), hs=range(120, -1, -1)):
  return [''.join(ink(CUTS[name].get((u, h, v))) for u in us) for h in hs]
def with_layers(rows, high=120, base=TOP):
  return [f'{base + high - i:3} {r}'.rstrip() for i, r in enumerate(rows)]
def stage_map(dx=3, dz=6):
  rows = []
  for z in range(-144, 148, dz):
    row = ''
    for x in range(-144, 148, dx):
      hi = crest(x, z)
      mark = None
      for name, (cx, cz, _) in TOWERS.items():
        if max(abs(x - cx), abs(z - cz)) <= 14: mark = name[0].upper()
        if max(abs(x - cx), abs(z - cz)) <= 2: mark = 'O'
      if mark is None and hi is not None:
        area = [(a, b) for a in range(x, x + dx) for b in range(z, z + dz)]
        if any(B.get((a, TOP + 1, b)) == 'portal' for a, b in area): mark = '@'
        elif any(B.get((a, TOP, b)) == 'obsidian' for a, b in area): mark = 'a'
        elif any(B.get((a, TOP + 2, b)) == 'pillar' for a, b in area): mark = 'I'
        elif sum(B.get((a, TOP, b)) in ('bricks', 'purpur') for a, b in area) > 5: mark = '='
        elif hi > TOP: mark = '+' if hi - TOP < 5 else '%'
      row += mark or (' ' if hi is None else '.')
    rows.append(row.rstrip())
  return [r for r in rows if r]
def shard_map():
  rows = [''.join(' ' if crest(x, z) is None else '*12345678'[shard(x, z)] for x in range(-144, 146, 4)).rstrip()
      for z in range(-144, 146, 8)]
  return [r for r in rows if r]
def island_cut():                        # west to east through the middle, one sign for 4 by 4
  rows = []
  for y in range(TOP + 13, TOP - 46, -4):
    rows.append(f'{y:3} ' + ''.join('#' if stage_rock(x, y, 0) else ' ' for x in range(-144, 146, 3)).rstrip())
  return [r for r in rows if len(r) > 4]
def harbour_map(x0, x1, z0, z1):         # from above: what stands on the ground, the roofs taken off
  rows = ['      ' + ''.join(str(abs(x) // 10 % 10) if x % 10 == 0 else ' ' for x in range(x0, x1 + 1))]
  for z in range(z0, z1 + 1):
    row = ''
    for x in range(x0, x1 + 1):
      col = [at((x, G + h, z)) for h in (2, 1, 0)]
      top = next((b for b in col if b not in (AIR, None)), None)
      wall = top != col[2] and top in ('bricks', 'purpur', 'spruce', 'plank') and at((x, G + 3, z)) not in (AIR, None,
          'rod', 'candle', 'candle_dead')
      if wall: row += '#'
      elif top is None:
        row += next((ink(b) for h in (-4, -5, -6) for b in [at((x, G + h, z))] if b not in (AIR, None, 'end_stone')),
            ' ')
      elif top == col[2] and top in ('bricks', 'purpur', 'end_stone', 'log', 'oak'):
        row += {'bricks': '=', 'purpur': '=', 'end_stone': '.'}.get(top, ',')
      else: row += ink(top)
    rows.append(f'{z:4}  ' + row.rstrip())
  return [r for r in rows if r[4:].strip()]
def section(x0, x1, y0, y1, zs):         # the harbour seen from the south: the first thing along z
  return [f'{y:3} ' + ''.join(next((ink(b) for b in (at((x, y, z)) for z in zs) if b not in (AIR, None)), ' ')
      for x in range(x0, x1 + 1)).rstrip()
          for y in range(y1, y0 - 1, -1)]
def fall_ticks(blocks, gravity=0.08 * 0.8):        # as Body::travel falls: the pull, then the drag of the air
  v = gone = 0.0
  t = 0
  while gone < blocks: gone += v; v = (v + gravity) * 0.98; t += 1
  return t
def port_hash(cells):                    # FNV-1a (64 bit) over the cells in the order y, z, x: x, y, z and the role
  h = 0xcbf29ce484222325
  for y, z, x in sorted((p[1], p[2], p[0]) for p, b in cells.items() if b is not None):
    for c in f'{x} {y} {z} {cells[x, y, z]};'.encode(): h = ((h ^ c) * 0x100000001b3) & 0xffffffffffffffff
  return '%016x' % h
def roles(cells):
  c = {}
  for b in cells.values():
    if b not in (AIR, None): c[b] = c.get(b, 0) + 1
  return ' '.join(f'{b} {n}' for b, n in sorted(c.items()))
def check_port():
  for name in TOWERS: print(f'{name} {port_hash(CUTS[name])}: {roles(CUTS[name])}')
  for name in TOWERS:
    print(f'{name} after the blast {port_hash(wreck(name, 1))}, after her blows {port_hash(wreck(name, 2))}')
  harbour()
  print('harbour', port_hash(B) + ':', roles(B))
def check_dark():                        # the light on the way up when every lamp of the tower has gone out
  bare = {p: b for p, b in B.items() if b != 'lamp'}
  got, seen = light(bare), walk(FOOT)
  for name in TOWERS:
    way = [p for p in path(seen, local(name, 0, CROWN + 1, 3)) if math.dist(p[::2], local(name, 0, 0, 0)[::2]) < 13
        and p[1] > TOP + 4]
    lows = [got.get(p, 0) for p in way]
    lamps = [p for p, b in CUTS[name].items() if b == 'lamp']
    rows = {}
    for p in lamps: rows[p[1]] = rows.get(p[1], 0) + 1
    print(f'  {name}: {len(lamps)} lamps in {len(rows)} layers, at most {max(rows.values())} in one;',
        'without them the way has light',
          round(sum(lows) / len(lows),
              1), 'on the mean and none on', round(100 * sum(n == 0 for n in lows) / len(lows)), '% of it')
def check_air():                         # the room she has to fly in, and where a step off the planks leads
  low = [(x + 0.5, z + 0.5) for x, z in {(x, z) for (x, y, z), b in B.items() if b not in FREE and y > TOP + 20}]
  for name, (r, y) in LOOPS.items():
    d = min(abs(math.hypot(x, z) - r) for x, z in low)
    print(f'  {name} circle, radius {r}, layer {y}: {d:.1f} blocks free to each side at every height over {TOP + 20}')
  free = min(math.hypot(x, z) for x, z in low), max(math.hypot(x, z) for x, z in low)
  print(f'  over layer {TOP + 20} nothing stands nearer to the middle than {free[0]:.1f}',
      f'nor further than {free[1]:.1f}')
  for name, sides in (('archive', (2, 1)), ('fork', (2, 0)), ('garden', (0, 1)), ('stack', (3, 2))):
    out = []
    for s in sides:
      r = {'fork': 12, 'stack': 12 if s % 2 == 0 else 11}.get(name, 11)
      u, v = side(s, 0, r)
      while (u, fl(12), v) in CUTS[name] and CUTS[name][u, fl(12), v] != AIR: r += 1; u, v = side(s, 0, r)
      x, y, z = local(name, u, fl(12) + 1, v)
      k = 0
      while at((x, y - 1 - k, z)) in FREE: k += 1
      out.append(f'{r - 1} blocks from the middle, a fall of {k}')
    print(f'  {name}: the planks end', '; '.join(out))
def times():
  for text, n in (('from the rim of the glass to the ground', 116), ('from the gallery through the well', 96),
      ('from the stage to the harbour', TOP - G),
                  ('from the roof of the End to the harbour', 319 - G)):
    print(f'  {text}: {n} blocks, {fall_ticks(n)} ticks, {fall_ticks(n) / 20:.1f} s')
```
<!-- END PLACES -->

## 20. The program of her body and her flight

Sections 6.1, 6.3, 6.7, 8.1, 8.2 and 7 (the ruin) rest on it; D1 ports `Place`, the poses and the joints of `body`, D2
`NET`, `WEB`, `cut` and the boxes, D6 `Leg` and the ways. Exec it with python3 and numpy and call `check()` (48 s). The
trial of the hands (arrows, steps aside, the blow) and the drawings of the poses stand in section 17 of dragon.md.
What `check()` printed for this file: 17 nets full and apart; 406 faces, 71 pieces; the heart seen whole from 4 to 40
blocks; on her circles a turn of 3.2 degrees at most and 11.2 blocks from a wall at the least; to a ruin 60 to 409
ticks from anywhere; while a crystal ticks as in 6.3; the Endermen as in 6.7; in 720 passes at men who stand, walk,
run and turn a turn of 6.0 degrees at most, the line at 0.98 to 1.04 of her speed, a ruin 3.0 blocks away at the
least, one given up; by arrows 250 ticks; by hand 3.4 blocks from his eye at the least.

<!-- PROGRAM DRAGON -->
```python
import math, os, random, statistics as st
import numpy as np
# ==== 1. her picture: every net as (u, v, wide, high, deep) in texels of a sheet 256 wide ======================
PACK = 'textures/Faithful 32x - 26.3/assets/minecraft/textures/entity/'
NET = {'trunk': (0, 0, 24, 24, 64), 'hind1': (0, 0, 16, 32, 16), 'horn': (0, 0, 2, 4, 6), 'fin': (48, 0, 2, 4, 6),
  'nostril': (112, 0, 2, 2, 4), 'hind3': (112, 0, 18, 6, 24), 'hind2': (196, 0, 12, 32, 12), 'skull': (112, 30, 16,
      16, 16),
  'snout': (176, 44, 12, 5, 16), 'jaw': (176, 65, 12, 4, 16), 'crest': (220, 53, 2, 6, 12), 'arm': (112, 88, 56, 8,
      8),
  'fore1': (112, 104, 8, 24, 8), 'hand': (112, 136, 56, 4, 4), 'fore3': (144, 104, 8, 4, 16), 'joint': (192, 104, 10,
      10, 10),
  'fore2': (226, 138, 6, 24, 6)}
# flat: columns from tip to body, rows from behind to the bone
WEB = {'web': (0, 88, 56, 56), 'webtip': (0, 144, 56, 56)}
def check_picture():
  if not os.path.exists(PACK): return print('picture: the pack is not here')
  from PIL import Image
  im = Image.open(PACK + 'enderdragon/dragon.png').convert('RGBA')
  f, a = im.width // 256, np.array(im)[:, :, 3] >= 128
  used = np.zeros_like(a)
  for n, (u, v, w, h, d) in NET.items():
    for x, y, p, q in ((u + d, v, 2 * w, d), (u, v + d, 2 * (w + d), h)):
      cut = np.s_[y * f:(y + q) * f, x * f:(x + p) * f]
      assert a[cut].all() and not used[cut].any(), n
      used[cut] = True
  for x, y, p, q in WEB.values(): used[y * f:(y + q) * f, x * f:(x + p) * f] = True
  print('picture:', len(NET), 'nets full and apart, 2 webs; texels in no net:', int((a & ~used).sum()))
def spot(net, face, x, y, z):
             # the texel at a point of a box whose corner of least x, y, z is 0, as box_faces lays it
  u, v, w, h, d = net
  return {'front': (u + d + x, v + d + h - y), 'back': (u + 2 * d + 2 * w - x, v + d + h - y),
      'low': (u + z, v + d + h - y),
          'high': (u + 2 * d + w - z, v + d + h - y), 'top': (u + d + x, v + z), 'under': (u + d + w + x, v
              + z)}[face]
def cut(net, lo, hi):                    # the six rectangles of a part of a box: column, row, wide, high
  (x0, y0, z0), (x1, y1, z1) = lo, hi
  u, v, w, h, d = net
  return {'front': (u + d + x0, v + d + h - y1, x1 - x0, y1 - y0), 'back': (u + 2 * d + 2 * w - x1, v + d + h - y1,
      x1 - x0, y1 - y0),
          'low': (u + z0, v + d + h - y1, z1 - z0, y1 - y0), 'high': (u + 2 * d + w - z1, v + d + h - y1, z1 - z0,
              y1 - y0),
          'top': (u + d + x0, v + z0, x1 - x0, z1 - z0), 'under': (u + d + w + x0, v + z0, x1 - x0, z1 - z0)}
def check_cut():
  net, lo, hi = NET['trunk'], (3, 5, 44), (21, 16, 64)
  for face, (c, r, a, b) in cut(net, lo, hi).items():
    got = [spot(net, face, x, y, z) for x in (lo[0], hi[0]) for y in (lo[1], hi[1]) for z in (lo[2], hi[2])]
    assert (min(g[0] for g in got), min(g[1] for g in got), max(g[0] for g in got), max(g[1] for g in got)) == (c, r,
        c + a, r + b), face
  print('cut: the rectangles of a part of the trunk lie where its points lie, on all six sides')
# ==== 2. her body: x to her left, y up, z ahead, in units of 1.5/16 of a block, from the heart =================
S = 1.5 / 16
deg = math.radians
def rx(a): s, c = math.sin(a), math.cos(a); return np.array([[1, 0, 0], [0, c, -s], [0, s, c]])      # + nose down
def ry(a): s, c = math.sin(a), math.cos(a); return np.array([[c, 0, s], [0, 1, 0], [-s, 0, c]])      # + to her left
def rz(a): s, c = math.sin(a), math.cos(a); return np.array([[c, -s, 0], [s, c, 0], [0, 0, 1]])      # + left wing up
class Place:
  def __init__(s, o=(0, 0, 0), r=np.eye(3)): s.o, s.r = np.array(o, float), r
  def at(s, p): return s.o + s.r @ np.array(p, float)
  def turned(s, off, yaw=0, pitch=0, roll=0): return Place(s.at(off), s.r @ ry(yaw) @ rx(pitch) @ rz(roll))
def pose(doors, neck, head, jaw, sweep, lift, tipsweep, tiplift, out, fore, hind, tailyaw, tail):
  a = lambda x: [deg(i) for i in x] if isinstance(x, tuple) else deg(x)
  return dict(doors=a(doors), neck=a(neck), head=a(head), jaw=a(jaw), sweep=a(sweep), lift=a(lift),
      tipsweep=a(tipsweep),
              tiplift=a(tiplift), out=a(out), fore=a(fore), hind=a(hind), tailyaw=a(tailyaw), tail=a(tail))
GLIDE = pose(0, (-14, -8, 2, 8, 8), 6, 4, 8, 8, 14, -10, 8, (75, 20, -10), (70, 25, -20), 0, (-2, 1))
UP = pose(0, (-10, -6, 0, 6, 6), 6, 4, 2, 38, 6, 12, 8, (75, 20, -10), (70, 25, -20), 0, (-2, 1))
DOWN = pose(0, (-16, -10, 2, 10, 10), 6, 4, 12, -28, 20, -20, 8, (75, 20, -10), (70, 25, -20), 0, (-2, 1))
DIVE = pose(112, (-74, -10, 22, 36, 30), 16, 36, 34, 30, 30, -16, 26, (72, 24, -30), (80, 18, -20), 0, (-1, 1))
LIE = pose(0, (14, 10, 0, -10, -14), 0, 3, -30, 6, 60, -8, 14, (-82, -6, 0), (78, 14, -14), 50, (3, 0))
def body(c):
  b, out = Place(), []
  def add(n, f, lo, hi): out.append((n, f, lo, hi))
  add('trunk', b, (-12, -8, -58), (12, 16, -14)); add('trunk', b, (-12, 8, -14), (12, 16, 6))
  add('trunk', b, (-9, -8, -14), (9, -5, 3))
  for s in (-1, 1):
    x = lambda p, q: tuple(sorted((s * p, s * q)))
    a = x(9, 12); add('trunk', b, (a[0], -8, -14), (a[1], 8, 3))
    a = x(0, -12); add('door', b.turned((s * 12, 0, 3), s * c['doors']), (a[0], -8, 0), (a[1], 8, 3))
  for z in (-50, -34, -18): add('crest', b, (-1, 16, z - 6), (1, 22, z + 6))
  n = b.turned((0, 13, 0))
  for k in range(5):
    n = n.turned((0, 0, 9 if k else 0), 0, c['neck'][k]); add('neck', n, (-5, -5, -1), (5, 5, 9))
    add('fin', n, (-1, 5, 1), (1, 9, 7))
  h = n.turned((0, 0, 8), 0, c['head']); add('skull', h, (-8, -8, 0), (8, 8, 16))
  add('snout', h, (-6, -4, 14), (6, 1, 30))
  for s in (-1, 1):
    add('horn', h, (4 * s - 1, 8, 3), (4 * s + 1, 12, 9)); add('nostril', h, (4 * s - 1, 1, 24), (4 * s + 1, 3, 28))
  add('jaw', h.turned((0, -4, 14), 0, c['jaw']), (-6, -4, 0), (6, 0, 16))
  for s in (-1, 1):
    x = lambda p, q: tuple(sorted((s * p, s * q)))
    w = b.turned((10 * s, 13, -6), -s * c['sweep'], 0, s * c['lift']); a = x(0, 56)
    add('arm', w, (a[0], -4, -4), (a[1], 4, 4)); add('web', w, (a[0], 0, -60), (a[1], 0, -4))
    t = w.turned((56 * s, 0, 0), -s * c['tipsweep'], 0, s * c['tiplift'])
    add('hand', t, (a[0], -2, -2), (a[1], 2, 2)); add('webtip', t, (a[0], 0, -58), (a[1], 0, -2))
    l = b.turned((13 * s, -2, -10), s * c['out'], c['fore'][0]); add('fore1', l, (-4, -22, -4), (4, 2, 4))
    l = l.turned((0, -20, 0), 0, c['fore'][1]); add('fore2', l, (-3, -22, -3), (3, 2, 3))
    add('fore3', l.turned((0, -21, 0), 0, c['fore'][2]), (-4, -2, -4), (4, 2, 12))
    l = b.turned((14 * s, 2, -48), 0, c['hind'][0]); add('hind1', l, (-8, -28, -8), (8, 4, 8))
    l = l.turned((0, -26, 0), 0, c['hind'][1]); add('hind2', l, (-6, -30, -6), (6, 2, 6))
    add('hind3', l.turned((0, -28, 0), 0, c['hind'][2]), (-9, -4, -8), (9, 2, 16))
  t = b.turned((0, 9, -56))
  for k in range(12):
    t = t.turned((0, 0, -9 if k else 0), c['tailyaw'] / 12, c['tail'][0] if k < 4 else c['tail'][1])
    add('tail', t, (-5, -5, -9), (5, 5, 1)); add('fin', t, (-1, 5, -7), (1, 9, -1))
  return out
HEART = (-7, -5, -10), (7, 8, -2)
def meets(part, p, q):
  _, f, lo, hi = part
  a, v = f.r.T @ (p - f.o), f.r.T @ (q - p)
  t0, t1 = 0.0, 1.0
  for i in range(3):
    if abs(v[i]) < 1e-12:
      if not lo[i] <= a[i] <= hi[i]: return False
      continue
    x, y = sorted(((lo[i] - a[i]) / v[i], (hi[i] - a[i]) / v[i])); t0, t1 = max(t0, x), min(t1, y)
  return t0 <= t1
def check_body():
  sides = [((hi[0] - lo[0]) * (hi[1] - lo[1]), (hi[0] - lo[0]) * (hi[2] - lo[2]), (hi[1] - lo[1]) * (hi[2] - lo[2]))
      for _, _, lo, hi in body(GLIDE)]
  print('faces', sum(6 if min(a) > 0 else 1 for a in sides),
      '; half of them look at the eye; texels of that half in the sheet of 512:', sum(4 * sum(a) for a in sides))
  for name, c in (('GLIDE', GLIDE), ('UP', UP), ('DOWN', DOWN), ('DIVE', DIVE), ('LIE', LIE)):
    pts = np.array([f.at((x, y, z)) for n, f, lo, hi in body(c) for x in (lo[0], hi[0]) for y in (lo[1], hi[1])
        for z in (lo[2], hi[2])]) * S
    print(f'{name}: across {np.ptp(pts[:, 0]):.1f}, long {np.ptp(pts[:, 2]):.1f}, from {pts[:, 1].min():.2f} to '
          f'{pts[:, 1].max():.2f} blocks about the heart; pieces', len(body(c)))
  tip = next(f.at((0, -1.5, 30)) for n, f, lo, hi in body(LIE) if n == 'snout') * S
  print(f'LIE: the tip of her snout is {tip[2]:.1f} before the heart and {tip[1]:.2f} over it')
  parts = body(DIVE)
  for far in (4, 8, 16, 40):
    row = []
    for aside in (0, 1.5, 3, 5):
      e = np.array((aside, -0.38, far)) / S
      goals = [np.array((x, y, -2.0)) for x in range(-6, 7, 3) for y in range(-4, 8, 3)]
      row.append(sum(not any(meets(b, e, g) for b in parts) for g in goals) / len(goals))
    print(f'heart open, eye {far} blocks before it and 0, 1.5, 3, 5 aside: the part that is seen', row)
# ==== 3. her flight: curves of the third degree on the stage of places.md =======================================
TOP, RIM = 199, 136
FEET, HALF = TOP + 1, 12.0
TOWERS = np.array([(-64, -64), (64, -64), (64, 64), (-64, 64)], float) + 0.5
V = lambda *a: np.array(a, float)
ln = np.linalg.norm
unit = lambda a: a / ln(a)
flat = lambda a: V(math.cos(a), 0, math.sin(a))
class Leg:                               # from a place and a way of flying to the next, in T ticks
  def __init__(s, p0, d0, v0, p1, d1, v1, T=None, k=1.10):
    s.T = T or max(6, round(k * ln(p1 - p0) / ((v0 + v1) / 2)))
    m0, m1, u = d0 * v0 * s.T, d1 * v1 * s.T, np.linspace(0, 1, s.T + 1)[:, None]
    s.P = (2 * u**3 - 3 * u * u + 1) * p0 + (u**3 - 2 * u * u
        + u) * m0 + (3 * u * u - 2 * u**3) * p1 + (u**3 - u * u) * m1
    s.D = ((6 * u * u - 6 * u) * p0 + (3 * u * u - 4 * u + 1) * m0 + (6 * u - 6 * u * u) * p1
        + (3 * u * u - 2 * u) * m1) / s.T
    s.sp = ln(s.D, axis=1)
    n = s.D / s.sp[:, None]
    s.turn = float(np.degrees(np.arccos(np.clip((n[1:] * n[:-1]).sum(1), -1, 1))).max())
  def end(s): return s.P[-1], unit(s.D[-1]), float(s.sp[-1])
def wall(leg, below, skip=None):         # how near the heart comes to the wall of a tower that stands
  q, t = leg.P[leg.P[:, 1] < below], np.delete(TOWERS, skip, 0) if skip is not None else TOWERS
  return 1e9 if len(q) == 0 else float((np.abs(q[:, None, [0, 2]] - t[None]).max(2) - HALF).min())
def on_ring(a, r, h, sense): return flat(a) * r + V(0, h, 0), V(-math.sin(a), 0, math.cos(a)) * sense
RINGS = ((52, TOP + 70), (124, TOP + 88))                       # places.md: the two circles seen through the windows
CRUISE = 0.95
def circling(rnd, him, keep, ticks):
  now, t, tries, out = 1, 0, 0, []
  p, d = on_ring(0, *RINGS[1], 1); sp = CRUISE
  while t < ticks:
    a0 = math.atan2(p[2], p[0])
    for k in range(9):                   # the ninth try stays on its ring, which is always free
      to = now if k == 8 or rnd.random() < .5 else 1 - now
      r, h = RINGS[to]
      q, e = on_ring(a0 + deg(35 if k == 8 else rnd.uniform(35, 80)), r, h + (0 if k == 8 else rnd.uniform(-5, 5)), 1)
      leg = Leg(p, d, sp, q, e, CRUISE, k=1.12); tries += 1
      far = float(ln(leg.P - him, axis=1).min())
      if k == 8 or (leg.turn <= 4 and wall(leg, TOP + 130) >= 13 and far >= keep and leg.sp.max() < 1.6 * CRUISE
          and leg.sp.min() > .6 * CRUISE):
        break
    now = to; out.append((leg.turn, wall(leg, TOP + 130), far, leg.T, k == 8)); p, d, sp = leg.end(); t += leg.T
  return out, tries
def check_circling():
  for name, him, keep in (('on the ground', V(0, FEET, 40), 40), ('at the foot of a tower', V(-50, FEET, -50), 40),
      ('on storey 8', V(-56, TOP + 69, -64), 30),
                          ('on the crown', V(-58, TOP + 110, -58), 40), ('on the outer plank',
                              V(-76, TOP + 110, -64), 40)):
    o, tries = circling(random.Random(4), him, keep, 20000)
    print(f'phase one, he is {name}: {len(o)} legs, {sum(x[4] for x in o)} on the last try, turn at most '
          f'{max(x[0] for x in o):.1f} degrees a tick, '
          f'nearest wall {min(x[1] for x in o):.1f}, nearest to him {min(x[2] for x in o):.1f}, ticks '
          f'{min(x[3] for x in o)} to {max(x[3] for x in o)}, tries a leg {tries / len(o):.1f}')
def to_ruin(p, d, sp, tower, ticks=None):  # onto the circle round the ruin, from either side: quickest, or in `ticks`
  c, v, best = V(TOWERS[tower][0], TOP + 40, TOWERS[tower][1]), NEAR_RUIN * math.tau / BLOWS / EACH, None
  for k in range(48):
    q, e = on_ring(math.tau * (k // 2) / 24, NEAR_RUIN, 0, 1 if k % 2 else -1)
    way = Leg(p, d, sp, c + q, e, v, T=ticks, k=1.15)
    if way.turn > 6 or way.sp.max() > 1.9 or way.sp.min() < .3 or wall(way, TOP + 130, tower) < 12: continue
    if best is None or (way.T, way.turn) < (best.T, best.turn): best = way
  return best
FIRST_BLOW = 360                         # 60 after the blast at 300 (24.2)
def shy(rnd, tower):                     # while a crystal ticks: away from its tower, and yet at the ruin in time
  now, sense, c, t, far = rnd.randrange(2), rnd.choice((-1, 1)), TOWERS[tower], 0, []
  p, d = on_ring(rnd.uniform(0, math.tau), *RINGS[now], sense); sp = CRUISE
  dist = lambda leg: [float(x) for x in ln(leg.P - V(c[0], TOP + 4, c[1]), axis=1)]
  while True:
    a0, ways = math.atan2(p[2], p[0]), []
    for k in range(24):                  # also the other way round, which on her own circles she never does
      s, (r, h) = sense if k % 3 else -sense, RINGS[k % 2]
      q, e = on_ring(a0 + s * deg(rnd.uniform(35, 80)), r, h + rnd.uniform(-5, 5), s)
      leg = Leg(p, d, sp, q, e, CRUISE, k=1.12)
      if leg.turn > 4 or wall(leg, TOP + 130) < 13 or leg.sp.min() < .6 * CRUISE or leg.sp.max() > 1.6 * CRUISE:
        continue
      f = dist(leg); ways.append((4 * min(min(f), 70) + min(f[-1], 150), k, leg, s, k % 2))
    ways.sort(key=lambda w: -w[0]); left, go = FIRST_BLOW - t, None
    for late in (0, 70):                 # the farthest way from whose end she still gets there; else she sets out
      go = next((w for w in ways for on in (to_ruin(*w[2].end(), tower),) if on and w[2].T + on.T <= left + late), None)
      if go: break
      out = [w for n in (0, -6, -12, -18, 10, 20, 30, 45, 60, 80) for w in (to_ruin(p, d, sp, tower, left + n),) if w]
      if left < 60 and to_ruin(p, d, sp, tower): out = out or [to_ruin(p, d, sp, tower)]
      if out: return t + out[0].T, t, far + dist(out[0]), out[0].turn
    if go is None:                       # on along her ring, which is always free, and late
      q, e = on_ring(a0 + sense * deg(35), *RINGS[now], sense)
      go = 0, 0, Leg(p, d, sp, q, e, CRUISE, k=1.12), sense, now
    _, _, leg, sense, now = go; far += dist(leg)[:-1]; p, d, sp = leg.end(); t += leg.T
def check_shy():
  rnd = random.Random(3); runs = [shy(rnd, k % 4) for k in range(40)]
  of = lambda f: sorted(f(r) for r in runs)
  there, out, near = of(lambda r: r[0]), of(lambda r: r[1]), of(lambda r: min(r[2][76:301]))
  print(f'while a crystal ticks: she sets out for its tower at {out[20]} at the median and is there at {there[0]} to '
        f'{there[-1]}, {there[20]} at the median, {there[35]} in 36 of 40; until the blast never nearer to the crystal '
        f'than {near[0]:.0f}, {near[20]:.0f} at the median; turn at most {max(r[3] for r in runs):.1f}')
BAYS = ((-52, 116, 28), (52, 116, 28))   # as in section 19
def shades(rnd):                         # 24 Endermen: where each stands, where and when he goes over the edge
  out = []
  for i in range(14):                    # four close before him, ten in a loose half circle; each on his own side
    s = 1 if i % 2 else -1
    if i < 4: x, z = s * rnd.uniform(4, 12), rnd.uniform(98, 106)
    else: x, z = s * (4 + 3 * i * rnd.uniform(.4, .8)), rnd.uniform(74, 100)
    a = deg(rnd.uniform(150, 195) if i < 4 else rnd.uniform(94, 141))      # on the shore of his bay, facing the stump
    to = s * (52 + 28 * math.cos(a)), 116 - 28 * math.sin(a); out.append([math.dist((x, z), to) / .42, x, z, *to])
  first, line = sorted(out[:4]), sorted(out[4:])
  for n, o in enumerate(first): o[0] = max(60 + 8 * n + o[0], 90 + 12 * n)
  for n, o in enumerate(line): o[0] = max(62 + o[0], 110 + 17 * n)          # one after the other
  return first + line
def check_shades():
  rnd, seen, when = random.Random(6), [], []
  for _ in range(300):
    o = [(t, math.dist((x, z), (.5, 118.5)), abs(math.degrees(math.atan2(x, 118.5 - z))))
        for t, _, _, x, z in shades(rnd)]
    seen.append(sum(far < 70 and b <= 62 for _, far, b in o)); when += [t for t, far, b in o if b <= 62]
  print(f'Endermen: of 24 at least {min(seen)} leap nearer than 70 blocks and within 62 degrees of his look, '
        f'{st.mean(seen):.1f} on the mean, at the ticks {min(when):.0f} to {max(when):.0f} of her coming')
def check_coming():
                       # out of the dark sky over the far towers, low over the middle, up to the ring
  him = V(0, FEET, 118)
  p0 = V(50, TOP + 150, -170); mid = V(6, FEET + 34, 8)
  drop = Leg(p0, unit(V(-.15, -.55, 1)), 1.2, mid, V(0, 0, 1), 1.5, k=1.05); p, d, s = drop.end()
  q, e = on_ring(deg(72), 124, TOP + 84, -1); out = Leg(p, d, s, q, e, CRUISE, k=1.12)
  for n, g in (('down to the middle', drop), ('up to the ring', out)):
    print(f'she comes, {n}: {g.T} ticks, turn {g.turn:.1f}, speed {g.sp.min():.2f} to {g.sp.max():.2f}, nearest '
          f'wall {wall(g, TOP + 130):.0f}, nearest to him {ln(g.P - him, axis=1).min():.0f}')
# round what is left of a tower: a blow at each of its six sides, 30 ticks apart, the first as she arrives
BLOWS, EACH, NEAR_RUIN = 6, 30, 15.0
def check_razing():
  into, off, turns, late = [], [], [], 0
  for tower in range(4):
    for a0 in range(0, 360, 15):
      for ring in RINGS:
        c = V(TOWERS[tower][0], TOP + 40, TOWERS[tower][1]); p, d = on_ring(deg(a0), *ring, 1)
        sp, on, best = CRUISE, 0, None
        while best is None:                # onto the circle round the ruin, from either side
          for k in range(48):
            q, e = on_ring(math.tau * (k // 2) / 24, NEAR_RUIN, 0, 1 if k % 2 else -1)
            way = Leg(p, d, sp, c + q, e, NEAR_RUIN * math.tau / BLOWS / EACH, k=1.15)
            if way.turn <= 6 and wall(way, TOP + 130, tower) >= 12 and way.sp.max() < 1.9 and (best is None
                or way.T < best[0].T):
              best = way, k
          if best is None:
            q, e = on_ring(math.atan2(p[2], p[0]) + deg(35), *ring, 1); g = Leg(p, d, sp, q, e, CRUISE, k=1.12)
            on += g.T; p, d, sp = g.end()
        way, k = best; into.append(way.T + on); turns.append(way.turn); late += into[-1] > FIRST_BLOW
        sense, a = (1 if k % 2 else -1), math.tau * (k // 2) / 24; p, d, sp = way.end(); outs = []
        for n in range(BLOWS - 1):
          q, e = on_ring(a + sense * math.tau / BLOWS * (n + 1), NEAR_RUIN, -2.0 * (n + 1), sense)
          g = Leg(p, d, sp, c + q, e, NEAR_RUIN * math.tau / BLOWS / EACH, T=EACH); turns.append(g.turn)
          p, d, sp = g.end()
        for m in range(36):
          q, e = on_ring(math.tau * m / 36, 124, TOP + 84, 1); g = Leg(p, d, sp, q, e, CRUISE, k=1.2)
          if wall(g, TOP + 130, tower) >= 12 and g.turn <= 6: outs.append(g.T)
        off.append(min(outs))
  print(f'razing: from her ring to the ruin {st.mean(into):.0f} ticks ({min(into)} to {max(into)}; more than the '
        f'{FIRST_BLOW} from the glass to the first blow: {late} of {len(into)}), '
        f'{(BLOWS - 1) * EACH} round it, off and up again {st.mean(off):.0f}; turn at most {max(turns):.1f}; never '
        f'within 12 of another tower')
STUMP, LOCK, OPEN, LEAD, RELAY = 11, 30, 54, 0.5, 10    # layers of rubble; ticks before the meeting; her aim
def speed(lost): return 1.35 + 0.13 * lost
def low_wall(leg):
  q = leg.P[leg.P[:, 1] < TOP + STUMP + 4]
  return 1e9 if len(q) == 0 else float((np.abs(q[:, None, [0, 2]] - TOWERS[None]).max(2) - HALF).min())
def fine(leg, low, ruin): return leg.turn <= 6 and leg.P[:, 1].min() >= TOP + low and low_wall(leg) >= ruin
def fan(k): return deg(10) * (k // 2 + k % 2) * (1 if k % 2 else -1)       # 0, 10, -10, 20, -20 ..
def the_line(s0, d0, sp, c, v):          # from the roar to him and up again: straight, at her speed; or None
  far = c - s0; T = round(float(ln(far)) / v)
  if not 24 <= T <= 38: return None
  f = unit(V(far[0], 0, far[2])); line = Leg(s0, d0, sp, c, f, v, T=T)
  up = Leg(c, f, v, c + f * 38 + V(0, 15, 0), unit(f + V(0, .55, 0)), v * .95, k=1.03)
  return (line, up) if fine(line, 2.5, 3) and fine(up, 2.5, 3) else None
def way_in(rnd, p, d, sp, him, run, v, old=None):    # to the start of a line; `old`: the side that she has chosen
  best = None
  for k in range(24 if old is None else 13):
    a = math.tau * (k + rnd.random()) / 24 if old is None else old + fan(k)
    f, far, T = flat(a), v * LOCK * .98, 70; ds = unit(f - V(0, math.tan(deg(12)), 0))
    for _ in range(3):                   # where he will be when she roars, if he goes on as he does
      c = him + run * (T + LEAD * LOCK) + V(0, 2.0, 0)
      s0 = c - f * far * math.cos(deg(7)) + V(0, far * math.sin(deg(7)), 0)
      way = Leg(p, d, sp, s0, ds, v, k=1.16 if old is None else 1.04); T = way.T
    if not fine(way, 5, 4) or way.sp.max() > 1.7 * v or old is None and T < 30: continue
    if the_line(s0, ds, v, c, v) is None: continue
    if old is not None: return way, a
    cost = T + rnd.uniform(0, 30)
    if best is None or cost < best[0]: best = cost, (way, a)
  return best and best[1]
def off_again(p, d, sp):                 # she breaks off: over him and up, past the ruins
  for k in range(19):
    f = flat(math.atan2(d[2], d[0]) + fan(k))
    leg = Leg(p, d, sp, p + f * 40 + V(0, 20, 0), unit(f + V(0, .5, 0)), 1.2, k=1.1)
    if fine(leg, 2.5, 2.5): break
  return leg
def round_on(p, d, sp, a):               # on round the middle, the way she flies already, as wide as she must
  a0 = math.atan2(p[2], p[0]); sense = 1 if d @ V(-math.sin(a0), 0, math.cos(a0)) >= 0 else -1
  for more in (0, 15, 30, 45, 60, 75):
    q, e = on_ring(a0 + sense * deg(a + more), 84, TOP + 46, sense); leg = Leg(p, d, sp, q, e, 1.15, k=1.2)
    if leg.turn <= 6: break
  return leg
def rest_of(leg, k):
  cut = Leg.__new__(Leg); cut.T, cut.P, cut.D, cut.sp = leg.T - k, leg.P[k:], leg.D[k:], leg.sp[k:]; return cut
class Man:                               # he stands, walks, runs, or runs and turns sharply every 7 s
  def __init__(s, rnd, how):
    s.r, s.how, s.sp, s.t = rnd, how, {'stands': 0, 'walks': .216}.get(how, .28), 0
    while True:
      r, a = 118 * math.sqrt(rnd.random()), rnd.uniform(0, math.tau); s.p = V(r * math.cos(a), FEET, r * math.sin(a))
      if s.free(s.p): break
    s.a, s.when = rnd.uniform(0, math.tau), rnd.randrange(140)
  def free(s, q): return ln(q[[0, 2]]) < 124 and (np.abs(q[[0, 2]] - TOWERS).max(1) > HALF + 2).all()
  def run(s): return flat(s.a) * s.sp
  def step(s):
    s.t += 1
    if s.how == 'runs and turns' and s.t % 140 == s.when: s.a += s.r.uniform(-2.5, 2.5)
    for _ in range(40):                  # neither over the edge nor into a ruin
      if s.sp == 0 or s.free(s.p + s.run() * 3): break
      s.a += s.r.uniform(-.8, .8)
    s.p = s.p + s.run()
def one_pass(rnd, m, v, her, log):       # she flies until she has met him; None after a minute without it
  used = 0
  def fly(leg, n=None):
    nonlocal used
    n = n or leg.T; u = leg.D[:n + 1] / leg.sp[:n + 1, None]
    log['turn'].append(float(np.degrees(np.arccos(np.clip((u[1:] * u[:-1]).sum(1), -1, 1))).max()))
    log['top'].append(float(leg.sp[:n + 1].max()) / v); log['wall'].append(low_wall(leg))
    for _ in range(n): m.step()
    used += n; her[:] = leg.P[n], unit(leg.D[n]), float(leg.sp[n])
  while used < 1200:
    got = way_in(rnd, *her, m.p, m.run(), v)
    if got is None: log['round'] += 1; fly(round_on(*her, 40)); continue
    (way, a), start, k = got, used, 0
    while way.T - k > RELAY + 5:         # every 10 ticks she lays her way anew, as he has moved
      fly(rest_of(way, k), RELAY); again = way_in(rnd, *her, m.p, m.run(), v, a); k += RELAY
      if again: (way, a), k = again, 0
    fly(rest_of(way, k)); legs = the_line(*her, m.p + m.run() * LEAD * LOCK + V(0, 2.0, 0), v)
    if legs is None: log['off'] += 1; fly(off_again(*her)); continue
    log['line'].append(legs[0].T); log['true'] += [float(legs[0].sp.min()) / v, float(legs[0].sp.max()) / v]
    fly(legs[0]); log['meet'].append(used - start); fly(legs[1]); return used
def check_passes(trials=60):
  for how in ('stands', 'walks', 'runs', 'runs and turns'):
    for lost in (0, 3, 5):
      rnd, v, her = random.Random(lost), speed(lost), [*on_ring(0, 84, TOP + 46, 1), 1.15]
      log, ticks = dict(turn=[], top=[], wall=[], line=[], true=[], meet=[], round=0, off=0), []
      for _ in range(trials):
        n = one_pass(rnd, Man(rnd, how), v, her, log)
        if n is None: continue
        if lost < 4 or rnd.random() < .5: g = round_on(*her, 30); her[:] = g.end(); n += g.T
        ticks.append(n / 20)
      print(f"phase two, he {how}, {lost} parts lost, {v:.2f} a tick: from pass to pass {st.mean(ticks):.1f} s "
            f"({min(ticks):.0f} to {max(ticks):.0f}), {st.mean(log['meet']) / 20:.1f} from choice to meeting; the "
            f"line {min(log['line'])} to {max(log['line'])} ticks at {min(log['true']):.2f} to {max(log['true']):.2f} "
            f"of her speed, before it {max(log['top']):.2f} at most; turn {max(log['turn']):.1f}; nearest ruin "
            f"{min(log['wall']):.1f}; broken off {log['off']}, given up {trials - len(ticks)} of {trials}")
CRY = 56                                 # so many layers over the middle she hangs and cries
def ascent(p, d):                        # 126 ticks to there, by the way that turns least: one leg, or two
  best = Leg(p, d, 0.9, V(0, TOP + CRY, 0), V(0, 1, 0), 0.35, T=126)
  for k in range(64 if best.turn > 6 else 0):
    a, r, s = math.tau * (k // 4) / 16, (30, 55)[k % 2], (-1, 1)[k // 2 % 2]
    q = flat(a) * r + V(0, TOP + 30, 0)
    e = unit(V(-math.sin(a), 0, math.cos(a)) * .8 * s - flat(a) * .6 + V(0, .35, 0))
    one, two = Leg(p, d, .9, q, e, 1.1, T=63), Leg(q, e, 1.1, V(0, TOP + CRY, 0), V(0, 1, 0), .35, T=63)
    worst = max(one.turn, two.turn)
    if worst < best.turn and one.P[:, 1].min() > TOP + 1.5: best = two; best.turn = worst
  return best
def check_death():
  rnd, turns = random.Random(8), []
  for _ in range(400):                   # struck anywhere, flying anywhere
    r, a = 125 * math.sqrt(rnd.random()), rnd.uniform(0, math.tau)
    p = V(r * math.cos(a), TOP + rnd.uniform(3, 20), r * math.sin(a))
    turns.append(ascent(p, unit(flat(rnd.uniform(0, math.tau)) + V(0, rnd.uniform(-.1, .4), 0))).turn)
  y = v = t = 0
  while y < CRY - 3: v += .10; y += v; t += 1
  turns.sort()
  print(f'arrows, the end: 24 + 126 + {100 - t} + {t} = 250 ticks from anywhere; the climb turns '
        f'{st.median(turns):.1f} degrees a tick at the median, {turns[380]:.1f} in 95 of 100, {turns[-1]:.1f} at most; '
        f'she strikes at {v:.1f}; at the cry she is {453 * 26 / math.hypot(CRY - 1.6, 40):.0f} pixels wide from 40 '
        f'blocks aside')
def mixed(a, b, s):
  part = lambda x, y: x + (y - x) * s
  return {k: [part(x, y) for x, y in zip(a[k], b[k])] if isinstance(a[k], list) else part(a[k], b[k]) for k in a}
def nearest(c, heart, eye):              # from the eye to the nearest piece of her, who flies along z
  e, out = (eye - heart) / S, []
  for _, f, lo, hi in c:
    q = f.r.T @ (e - f.o); out.append(float(ln(np.maximum(0, np.maximum(lo - q, q - np.array(hi))))) * S)
  return min(out)
def check_hand():                        # he is thrown 100 degrees off her way, to the side where he stands
  least, apart = [], []
  for v in map(speed, range(6)):
    plough = Leg(V(0, 2, 0), V(0, 0, 1), v, V(0, 1.8, 24), V(0, 0, 1), .06, T=round(45.6 / v))
    for aside, before in ((0, .5), (0, 2.5), (1, .5), (1, 2.5), (-1, .5), (-1, 2.5)):
      s, y, out, up = 1 if aside >= 0 else -1, 0.0, 1.8, .8; x, z = float(aside), before
      for k in range(45):
        h = plough.P[min(k, plough.T)] + V(0, 1.2 * math.sin(math.pi * min(1, k / 14)), 0)
        c = mixed(DIVE, UP, min(1, k / 4)) if k < 18 else mixed(UP, LIE, min(1, (k - 18) / 12))
        if k >= 5 and (k < 12 or k % 8 == 4): least.append(nearest(body(c), h, V(x, y + 1.62, z)))
        x += s * out * math.sin(deg(100)); z += out * math.cos(deg(100)); y = max(0, y + up)
        out *= .5 if y == 0 else .91; up = (up - G) * .98
      apart.append(float(ln(plough.P[-1] - V(x, 1.62, z))))
  print(f'by hand: from the 5th to the 44th tick no piece of her comes nearer to his eye than {min(least):.1f}; '
        f'then {min(apart):.0f} to {max(apart):.0f} blocks lie between them')
# ==== 4. the measures of a hit, the blow =======================================================================
R_HEART, RAM, R_BLOW, REACH, LIVE, SWERVE = 1.1, 1.6, 1.0, 3.0, 1, 8
def gap(p0, p1, q0, q1):                 # the least distance of two segments (segment_gap)
  u, v, w = p1 - p0, q1 - q0, p0 - q0
  a, e, f, c, b = u @ u, v @ v, v @ w, u @ w, u @ v
  den = a * e - b * b
  s = 0.0 if den < 1e-12 else min(1, max(0, (b * f - c * e) / den))
  t = (b * s + f) / e if e > 1e-12 else 0.0
  if t < 0 or t > 1: t = min(1, max(0, t)); s = min(1, max(0, (b * t - c) / a)) if a > 1e-12 else 0.0
  return float(ln(w + u * s - v * t))
def strikes(v, aside, click, yaw):
        # she comes along z; the click falls so many ticks before or after the meeting
  look = V(math.sin(deg(yaw)), .09, math.cos(deg(yaw))) * REACH
  for k in range(math.floor(click), math.floor(click) + LIVE + 1):
    a, b = V(aside, .38, -v * k), V(aside, .38, -v * (k + 1))
    if gap(V(0, 0, 0), look, a, b) <= R_BLOW: return True
    if aside < RAM and b[2] <= math.sqrt(RAM**2 - aside**2): return False
  return False
# ==== 5. throws ==================================================================
G = 0.064                                # R626: 0.8 of 0.08
def thrown(out, up):
  x = y = high = 0.0; t = 0
  while y >= 0: x += out; y += up; high = max(high, y); out *= .91; up = (up - G) * .98; t += 1
  return x, high, t
def check():
  check_picture(); check_cut(); check_body(); check_circling()
  check_shy(); check_shades(); check_coming(); check_razing(); check_passes(); check_death(); check_hand()
  for n, a in (('the brush', (2.4, 1.1)), ('the wind of her wings', (1.4, .6)), ('the end by hand', (1.8, .8))):
    print('thrown,', n, a, 'gives %.0f blocks out, %.0f high, %d ticks' % thrown(*a))
```
<!-- END DRAGON -->

## 21. What the critics said and was done otherwise

Three critics read this design before it became binding. Their findings were held against the code and the two
programs, and what they say of the code is so. That the owner's voyage lies docked at the west quay is taken from the
third critic, who read the save; it was not read again. What they asked for stands above, in these places: the pass at
a running man 6.3; kinds and not states 7.3; chunks that are not `Full`, damaged chunks 11.2, 14.7; the light map
14.5; one call for a tick 6.5, 14.4; the net under the stage 8.5; two zones 4.5; the true top of a tower 7.3; the step
of an arrow that sticks 6.5; `spared` 8; `left_platform` 14.1; clips on demand 10.3; the chimney 7.2; the glass and
the bow 7.2; the dead gate in the middle and the shut ones 4.4; fireballs while a crystal ticks 6.4; the drop at the
arrival 5; the throw aside 8.2; the bays 5, 6.7; the tired arm 6.6; the still dragon 8.2; the cry at 56 layers 8.1;
waking on the stage 11.3; things that spill 7.3, 8.3; the second store of arrows 9.2; the egg 8.4; the crystal that
answers 7.1; the end that waits 11.1; the glass that is not there yet 7.2; a save before the old gate 14.7; boats and
wings 8, 8.4; the gift as a state 8.4; `dragon reset` 11.4; one way to set him down 4.4; bars and music by place 10;
the ship docked at the south quay 9.3; three places for a gate 9.1; the level written twice, and the gate to his house
11.5.

**Followed in another way, or not at all:**

1. *"Lay the line only if its length is 0.8 to 1.2 of `v * 30`."* The line takes `length / v` ticks instead, 24 to 38,
   and is flown at `v`. With 30 ticks fixed her speed at the meeting would differ from pass to pass, and the time for
   the blow with it.
2. *"Hold the real meshes until the copy is drawn."* No rule in the renderer is needed: the lifted top stands for 6
   ticks in the very place of the true one, which goes only when the copy lets go.
3. *"In each tower one short drop on the way."* Not built. The stump at the arrival teaches the fall to everybody, and
   again after each death and each time the net catches him; a drop in each tower would change all four plans and their
   walks. The rule of the house says it in words in the two near towers.
4. *"Shoot from the far half of her ring."* She does not keep to a half. From there she could not be at the ruin 60
   ticks after the blast, as the design had promised: a conflict of its own that nobody had named. Now she keeps as
   far away as she can and still be there in time (6.3), and shoots on the way.
5. *"At least 8 leaps within 60 degrees of his look"*: from a round island no edge lies there within 70 blocks (it is
   131 blocks away at 66 degrees, worked out). So the land was changed and not only the places of the Endermen: two
   bays. The bound is 62 degrees; his picture reaches to 66.
6. *"Close the exit when she comes, or move it."* Both: it is moved behind the arrival, where he can always go home
   until `K`, and what lies in the middle has gone out from the start.
7. *"Set him who falls at the harbour on its cloth."* No: at the harbour the void stays what it is today. The net is
   for the stage alone, so no rule of today changes for one who has not met her.
8. *"The glass may be shot up the well."* Not from below `h` 100. The owner turns down the bow for the towers, and
   seven of twelve storeys would never be seen. It is one constant (12).
9. *"Keep stacks that wait for the cloth in the record."* The level knows no items. They wait in the session and fall
   at his feet before a save or a leaving (8.3), which loses nothing either.
10. *"The nine cells go dark"* when the gates are shut: they do not. It lasts 12 seconds, and it would be blocks
    written and taken back in chunks that are just about to go.

## 22. What was changed when it was built

The builders of the harbour (R642) and of the stage (R643) had a newer rule for stairs and drew with it. Where
this part and sections 5, 9, 15 or 19 differ, this part holds.

### 22.1 The harbour (R642)

The lead asks for 5 free cells before the foot and behind the head of every stair, in every lane, and 4 over each step;
that is newer than the design. The program had 3 at the lighthouse (all seven flights) and at the office. So the program
itself was changed first, drawn and walked through, and that was ported.

| | design | now |
|---|---|---|
| lighthouse | 13 across, 48 high | 17 across, 51 high, 5 cells at both ends of all flights, a rail round the head of each stair |
| the light | layers 112 to 114, `LAMP` (-79, 113, 79) | layers 114 to 116, middle (-79, 115, 79): the wider ledge would hide it from the cloth. From there 58 % of it is in sight, as before |
| in its storeys | nothing | what the keeper left, along the wall that no stair touches |
| its roof | purpur and bricks | the dark roof of the other houses |
| office | 13 by 11, x -46 to -34 | 17 by 11, x -50 to -34; the stair opening is railed; a counter; a second doorway to the south, where a way ends |
| lantern (-40, 0) | in the middle of the path to the west pier | (-40, -2), beside it |
| ways | | one more, to the door of the lighthouse: `way(-80, -67, 67, 69)` |
| the 16 lamps in hall, baggage shed and loft | 2 or 3 cells of air over each | a chain from each up to the roof |
| the five chains of the loft | three cells high, ending in the air | up to the roof, or to the lamp in their way. 58 cells of air are chain |

All cells that the design names (9.2, bell, egg, log, stones, gates) are where they were.

Hashes (`port_hash`), whole harbour with the house of before: design `f42fe40cee54e28b` (reproduced), now
`6248f72ffffb8adf`. The cells of `new_harbour` alone, which is what `TownPlan` has: design `8ed90e7244234dda`, now
`e63d92b2e344acb0`. The test has the last one. Before the chains the two were `0ff9f531a6c692db` and `c83f0f0a79db80ce`,
and the Rust sources of that state, interpreted, gave 34,454 of 34,454 cells alike, and the rock of island and moles alike
in every cell from layer 46 to 74.

The changed parts of the program, to be put into docs/dragon_design.md, 19 (the lead owns that file):

```python
OFFICE = ['####WWW###WWW####', '#.....12345.....#', '#.....12345.....#', '#...............#',
  'W.Th......T...BB#', 'W.TT.....hT.....D', 'W.Th......T.....D', '#.........t.....D',
  '#.qq..........p.#', '#.qJ...*......Bk#', '####WWW#DDD#WW###']
LOOKOUT = ['####WWW###WWW####', '#....-oooo/.....#', '#....-oooo/.....#', 'W....-----......W',
  'W.BB............W', '#.B.....TTT.....#', 'W.......TtT...e.W', 'W.......hhh.....W',
  '#.uU..........p.#', '#.............*.#', '##WWWWWWWWWWWWW##']
KEEPER = (('*.QqQ....BB..', '..q..........'), ('QqQQ.qQ....*.', 'q..Q.........'),
  ('p.Uu...B..*..', '.zzzz........'), ('*kk.q.TT...p.', '.......h.....'),
  ('BB..TtT..BB*.', '.....h.......'), ('*.yy.Qq.yy...', '..y.....y....'),
  ('qQ.TT.....*..', '...h.........'))
def lighthouse(cx, cz):                  # five cells before each foot and behind each head: so it is 17 across
  for k in range(8):                     # seven storeys of five layers, and the room of the light
    f = G + 5 * k
    for u in rng(8):
      for v in rng(8):
        m = max(abs(u), abs(v))
        if m == 8 and abs(u) == abs(v): continue
        B[(cx + u, f, cz + v)] = 'purpur' if m == 8 else 'bricks'
        for h in range(1, 5 if k < 7 else 11):
          b = AIR
          if m == 8:
            t = v if abs(u) == 8 else u
            b = 'glass' if k == 7 or abs(t) <= 1 and h in (2, 3) and k % 2 == (abs(u) == 8) else 'bricks'
            if abs(t) == 7 or abs(t) == 3 and k < 7: b = 'pillar'
          elif m <= 1: b = 'purpur' if k < 7 or h < 7 else 'lamp' if h < 10 else AIR
          B[(cx + u, f + h, cz + v)] = b
    if k < 7:
      for u, v in ((1, 0), (-1, 0)): B[(cx + u, f + 3, cz + v)] = 'lamp'
      for i in range(13):                # what the keeper left, along the wall that no stair touches
        for r in (7, 6):
          u, v = side(k + 3, i - 6, r)
          for h, b in enumerate(SIGN[KEEPER[k][7 - r][i]]): B[(cx + u, f + 1 + h, cz + v)] = b
    if k:                                # a rail round the head of the stair that comes up here
      for i, r in [(i, 5) for i in range(-3, 2)] + [(-3, 6), (-3, 7)]:
        u, v = side(k, i, r)
        B[(cx + u, f + 1, cz + v)] = 'rail'
  for k in range(7):                     # five steps on each side, five free cells at both ends
    s, f = (k + 1) % 4, G + 5 * k
    for i in range(5):
      for r in (6, 7):
        u, v = side(s, i - 2, r)
        for h in range(2, 6): B[(cx + u, f + i + h, cz + v)] = AIR
        B[(cx + u, f + i + 1, cz + v)] = 'up_' + SIDE[s][0]
        if i: B[(cx + u, f + i, cz + v)] = 'purpur'
  f = G + 35
  for u in rng(10):                      # a foot round the tower, a ledge, and on it the walk round the light
    for v in rng(10):
      m, w = max(abs(u), abs(v)), abs(u) + abs(v)
      if m == 9 and w < 18 and not (v == -9 and abs(u) <= 2): B[(cx + u, G + 1, cz + v)] = 'purpur'
      if m == 9 and w < 18: B[(cx + u, f - 1, cz + v)] = 'purpur'
      if (m >= 9 or w == 16) and w <= 19: B[(cx + u, f, cz + v)] = 'purpur'
      if m == 10 and w <= 19: B[(cx + u, f + 1, cz + v)] = 'bars'
      for i in range(5):
        if m <= 9 - 2 * i and w < 18 - 4 * i: B[(cx + u, f + 11 + i, cz + v)] = 'roof'
  B[(cx, f + 16, cz)] = 'rod'
  for t in (-1, 0, 1):
    for h in (1, 2, 3): B[(cx + 8, f + h, cz + t)] = AIR; B[(cx + t, G + h, cz - 8)] = AIR
  B[(cx - 3, G + 1, cz + 2)] = 'table'; B[(cx - 3, G + 2, cz + 2)] = 'candle'; B[(cx - 3, G + 1, cz + 3)] = 'chair'; B[(cx - 2, G + 1, cz + 3)] = 'barrel'
def hang(x, y, z):                       # a chain up to what is over it: a roof, or a lamp
  while at((x, y, z)) == AIR: B[(x, y, z)] = 'chain'; y += 1
# and in new_harbour(), GATE and PLACES:
#   after B[(x, G + 5 + (x0 > 7), z)] = 'lamp', in the same loop: hang(x, G + 6 + (x0 > 7), z)
#   after that loop, before lighthouse(..): for x in range(45, 58, 3): hang(x, G + 4, 12)
#   draw(-50, G, 26, OFFICE, 'bricks', 4); draw(-50, G + 5, 26, LOOKOUT, 'purpur', 4, 'log')
#   roof(-50, -34, 26, 36, G + 10)
#   way(2, 26, -46, -42); way(-80, -67, 67, 69)
#   the lantern (-40, 0) is (-40, -2); LAMP is (-79, G + 43, 79)
#   PLACES 'the walk round it' is (-70, G + 36, 79); in check_harbour the lamp is looked for at y in (42.5, 43.5, 44.5)
```

### 22.2 The stage (R643)

#### FIRST: the program was amended, so the hashes of the design do not hold

The brief says "port it cell for cell", and the design has a hash for every
tower. The newer word of the lead asks for 5 free cells before the foot and
behind the head of every flight in every lane (4 where the building leaves no
more) and for 4 free cells over each step. The program as it stands in the
design has 3 cells at the top of the Archive (storeys 9 to 12), at all crown
stairs of all four towers, at the outer lanes of three grand stairs, in most
lanes of the Garden, and 3 cells over the steps of every flight. Both cannot
be had, so the newer word was followed. The program was run as it is first:
all hashes of 15 D4 came out, so the starting point is that of the design.

What was changed stands below as a function over the TEXT of the program. The
lead can apply it to docs/dragon_design.md, 19 (this copy of the documents was
not writable for me). To run it:

```python
def block(path, a, b):
  t = open(path).read().split(a)[1].split(b)[0]
  return t.split('```python\n')[1].rsplit('```', 1)[0]
n, g = {}, {}
exec(block('NOTES.md', '<!-- AMENDMENT' + ' -->',
           '<!-- END' + ' AMENDMENT -->'), n)
p = block('docs/dragon_design.md', '<!-- PROGRAM PLACES -->',
          '<!-- END PLACES -->')
exec(n['amend'](p), g)
g['stage'](); g['check_stage'](); g['check_port']()
```

<!-- AMENDMENT -->
```python
def amend(p):                            # the program of docs/dragon_design.md, 19, with room at its stairs
  def swap(old, new, times=1):
    nonlocal p
    assert p.count(old) == times, (p.count(old), old)
    p = p.replace(old, new)
  # 1. four free cells over each step, not three
  swap("      for k in range(2, 5): sput(s, t0 + i, h + i + k, r, AIR)\n",
       "      for k in range(2, 6): sput(s, t0 + i, h + i + k, r, AIR)\n")
  # 2. the crown: landings of five by five, their posts in the parapet
  swap("kind='', foot=(7, 6)):", "kind='', foot=(9, 8)):")
  swap("    for t in (5, 6, 7):\n      for r in (4, 5, 6): sput(a, t, h, r, cap)\n",
       "    for t in range(5, 10):\n      for r in range(4, 9): sput(a, t, h, r, cap)\n")
  # 3. the Archive: three stages a step apart, so that the top one has room; its stairs begin beside the door
  swap("RA = [11] * 5 + [9] * 4 + [8] * 3 + [7]", "RA = [11] * 5 + [10] * 4 + [9] * 4")
  swap("    f, r, s = fl(k), RA[k], k % 4\n", "    f, r, s = fl(k), RA[k], (k + 3) % 4\n")
  swap("    if k and r > 8:\n", "    if 0 < k < 9:\n")
  swap("    shaft(k, k + 2)\n", "    shaft(k, k + 1)\n")
  swap("  crown(6, 6, 3, (2, 1))\n", "  crown(8, 8, 3, (2, 0))\n")
  swap("sput(s + 1, 2, f + 2, 5, 'candle')\n",
       "sput(s + 1, 2, f + 2, 5, 'candle'); sput(s + 1, 3, f + 1, 5, 'chair')\n")
  swap("    flight(k, fl(k), range(low - 3, low))\n", "    flight(k + 3, fl(k), range(low - 3, low))\n")
  swap("""  for t in rng(2):
    for h in range(5, 10): put(t, h, 11, AIR)
  for k in (5, 9):
""", """  portal(11)
  for k in (5, 9):
""")
  swap("      for h in range(1, 4): sput(k + 2, t, fl(k) + h, RA[k], AIR)\n",
       "      for h in range(1, 4): sput(2, t, fl(k) + h, RA[k], AIR)\n")
  swap("  balcony(3 + 2, 3, 11, 'purpur', 'rail'); balcony(7 + 2, 7, 9, 'purpur', 'rail')\n",
       "  balcony(1, 4, 11, 'purpur', 'rail'); balcony(1, 8, 10, 'purpur', 'rail')\n")
  swap("      for r, f in ((10, fl(5)), (9, fl(9))):\n", "      for r, f in ((11, fl(5)), (10, fl(9))):\n")
  swap("""  for a in (-7, 7):
    for b in (-7, 7): fill([a], range(fl(12) + 1, 103), [b], 'pillar'); put(a, 103, b, 'rod')
""", """  for a in (-9, 9):
    for b in (-9, 9): fill([a], range(fl(12) + 1, 103), [b], 'pillar'); put(a, 103, b, 'rod')
""")
  swap("def balcony(s, k, r, cap, rail, half=2):", """def portal(v, cap='purpur', post='pillar'):          # the door over the grand stair: as wide as the stair, and framed
  for u in (-4, 4): fill([u], range(5, 10), [v], post)
  fill(rng(4), [10], [v], cap); fill(rng(3), range(5, 10), [v], AIR)
def balcony(s, k, r, cap, rail, half=2):""")
  # 4. the Fork: its gallery reaches to the ends of the blades, its horns stand on it and not on a rail, and those who
  # sang there have rooms: in both blades, at the end that lies away from the bridge
  swap("""  for a in (-1, 1): put(a * 11, 120, 0, 'rod')
  balcony(3, 4,""", """  for a in (-1, 1): put(a * 11, 120, 0, 'rod')
  sing()
  balcony(3, 4,""")
  crowned = "  crown(8, 7, 0, (2, 0), 'dark', 'dark_edge', 'rail_dark', dk, (5, 4))\n"
  swap(crowned, "")
  swap("""      for i in range(5, 12):
        put(a * i, f, v, 'dark')
      for i in (9, 10, 11):
""", """      for i in range(5, 12): put(a * i, f, v, 'dark')
  crown(8, 9, 0, (2, 0), 'dark', 'dark_edge', 'rail_dark', dk)
  for v in rng(10):
    for a in (-1, 1):
      for i in (9, 10, 11):
""")
  swap("def fork():\n", """SONGS = ['.....|..h..|.heh.|.....|p...p',      # one book for three
  '.....|.....|Uu...|.....|Uu..B',               # two beds
  '.....|.zzz.|.zzz.|.zzz.|B.B.B',               # a rug, and the notes
  '.....|.....|..h..|.hTh.|..t..',               # a table at the window
  '.....|q....|.....|h...p|T.Bqq']               # what a choir leaves in a corner
def sing():                              # from the nave outward, and from the stairs to the end of the blade
  for k in range(STOREYS):
    far = 1 if k % 2 == 0 else -1        # the bridge lies on the other side
    for a, n in ((-1, k), (1, k + 2)):
      for j, row in enumerate(SONGS[n % 5].split('|')):
        for i, c in enumerate(row):
          for h, b in enumerate(SIGN[c]): put(a * (6 + i), fl(k) + h + 1, far * (5 + j), b)
def fork():
""")
  # 5. the Garden: no tree before a stair, a rim that leaves four cells, a door as wide as its stair
  swap("RC = [10, 10, 10, 11, 11, 12, 12, 12, 11, 11, 10, 10]\n", """RC = [11] * 5 + [12] * 3 + [11] * 4
def climbs(u, v, k):                     # before the foot of the flight of storey k, or behind the head of the last one
  return any(side(s, t, q) == (u, v) for q in range(4, 8) for s, ts in ((k, range(-11, -4)), (k - 1, range(4, 12)))
      for t in ts)
""")
  swap("        bed = inner and m >= 8 and k < 12 and not (k == 0 and v > 5)\n",
       "        bed = inner and m >= 8 and k < 12 and not (k == 0 and v > 5) and not climbs(u, v, k)\n")
  swap("""  for t in rng(2):
    for h in range(5, 11): put(t, h, 10, AIR)
""", """  for t in rng(3):
    for h in range(5, 11): put(t, h, 11, AIR)
""")
  swap("  crown(6, 6, 2, (0, 1))\n", "  crown(8, 8, 2, (0, 1))\n")
  # 6. the Stack: a door as wide as its stair
  swap("""  for t in rng(2):
    for h in range(5, 10): put(t, h, 9, AIR)
""", "  portal(9, 'log', 'log')\n")
  swap("  crown(6, 7, 0, (3, 2))\n", "  crown(8, 8, 0, (3, 2))\n")
  # 7. the island: each rod stands on its own pillar and not over it in the air
  swap("        if (i + (s > 0)) % 2 == 0: B[(x, TOP + high + 1, z)] = 'rod'\n",
       "        own = high - (mix(0, 0, i, n) % 3 if high > 3 else 0)\n"
       "        if (i + (s > 0)) % 2 == 0: B[(x, TOP + own + 1, z)] = 'rod'\n")
  # 8. (second writer) the Garden: its slanting sides stand over each other, so that every flight has five cells at both
  # ends and every corner a post; planks that reach over the ledge; leaves that grow out of the tower and do not float
  # beside it; and on every floor what those who planted have left there
  swap("def eight(u, v, r): return max(abs(u), abs(v)) <= r and abs(u) + abs(v) <= r + 5\n",
       "def eight(u, v, r, cut=17): return max(abs(u), abs(v)) <= r and abs(u) + abs(v) <= cut\n")
  swap("        inner = eight(u, v, r - 1)\n", "        inner = eight(u, v, r - 1, 16)\n")
  swap("          post = t % 4 == 0 if m == r else abs(abs(u) - abs(v)) == 1\n",
       "          post = abs(t) in (2, 17 - r) if m == r else abs(abs(u) - abs(v)) == 1\n")
  swap("""      for i in range(12):
        c = 8 + round(4 * math.sin(i / 11 * math.pi / 1.6))
        for w in (0, 1) if c > 9 else (0,):
          for (u, v) in ((c, c - w), (c - w, c)):
            if T.get((a * u, 83 + i, b * v)) in (None, AIR): put(a * u, 83 + i, b * v, 'purpur')
      put(a * 11, 95, b * 11, 'rod')
""", """      for i, c in enumerate(CALYX):
        for u in (c - 1, c):
          for v in (c - 1, c):
            if u + v > 17: put(a * u, 84 + i, b * v, 'purpur')
      put(a * 12, 96, b * 12, 'rod')
  for p in (0, 1): fill_side(p, rng(1), fl(12), (13, 14), 'purpur')
""")
  swap("  put(0, fl(11) + 1, -7, 'lectern')      # the rule of the house, on the last floor before the crown\n",
       """  for k in range(STOREYS):               # on the last floor before the crown lies the rule of the house
    for t, c in enumerate(TENDED[k % 4] if k < 11 else '..heh..'):
      for h, b in enumerate(SIGN[c]): sput(k + 1, t - 3, fl(k) + h + 1, 7, b)
""")
  swap("def climbs(u, v, k):", """CALYX = (9, 9, 9, 9, 9, 10, 10, 10, 11, 11, 12, 12)
TENDED = ['..hth..', 'pp...bb', '.b.qqq.', 'p.hTh.p']      # along the wall that has neither stairs nor a gap
def fill_side(s, ts, h, rs, b):
  for t in ts:
    for r in rs: sput(s, t, h, r, b)
def climbs(u, v, k):""")
  # 9. (second writer) the Stack: nothing stands over the holes of its stairs any more; windows in both long walls, so
  # that no house is blind on one side; a nook in the empty corner by the door; rails at the ends of the ledges; and the
  # roof of the last house is a ledge with a rail, over which its plank reaches
  i, j = p.index("ROOMS = [ "), p.index("SIGN = {")
  p = p[:i] + """ROOMS = [                                # u -11 to -5 from left to right, v -1 to 8 from top to bottom
  ('boots and lanterns', '.......|h......|h......|h......|qq....p|q.....p|.......|b.....q|bb....q|b..*...'),
  ('kitchen',            '.......|k......|k......|k..TT..|p..Tt..|b..TT..|b......|b......|BB.....|BB..*..'),
  ('the long table',     '.......|..h.h..|.TTtTT.|..h.h..|.......|..h.h..|.TTtTT.|....h..|.......|p..*..p'),
  ('eight bunks',        '.......|Uu.....|.......|Uu...uU|.......|Uu...uU|.......|Uu...uU|.......|Uu.*.pt'),
  ('the children',       '.......|Uu.....|....zzz|Uu..zzz|....zpz|Uu..zzz|.......|B..hT..|B...t..|B..*...'),
  ('the wing maker',     '.......|yy.....|y...TT.|....Tt.|y...TT.|y...h..|.......|qBBB...|q......|...*..p'),
  ('oil and wicks',      '.......|.......|bb..bb.|bb..bb.|.......|bb..bb.|bb..bb.|c......|c......|...*...'),
  ('the school',         '.......|TTTTT..|.......|h.h.h..|.......|h.h.h..|.......|B.....B|B.....B|B..*..B'),
  ('one who was ill',    '.......|.......|.......|pUu....|.Uu.h..|.......|...T...|...t...|.......|p..*...'),
  ('two who sang',       '.......|Uu.....|Uu.....|....h..|....T..|p...t..|....h..|.......|BB.....|...*...'),
  ('the watch',          '.......|th.....|.......|.......|.......|.......|th.TTT.|...TtT.|...h...|B..*..B'),
  ('empty and swept',    '.......|.......|.......|.......|...e...|.......|.......|.......|p......|.......')]
NOOKS = [                                # u 2 to 5, v 4 to 8: the corner beside the door to the ledge
  '....|...q|...q|...b|..bb', '....|....|.hTh|.hth|....', '....|...T|...T|...b|..Bb', '....|...h|...h|....|.B.B',
  '....|..zz|..zz|...q|..qp', '....|...y|..yy|....|qTTt', '....|..bb|..bb|....|....', '....|..BB|....|..hT|...t',
  '....|...b|...T|...t|....', '....|.zzz|.zhz|.zzz|...B', '....|...q|..ht|....|..qq', '....|....|....|....|....']
""" + p[j:]
  swap("            if u == -12 and v in (-5, -4, 0, 1, 5, 6) and 3 <= h <= 5: b = 'glass'\n",
       "            if u in (-12, 6) and v in (-5, -4, 0, 1, 5, 6) and 3 <= h <= 5: b = 'glass'\n")
  swap("""        for h, b in enumerate(SIGN[c]): w(i - 11, h + 1, j - 1, b)
""", """        for h, b in enumerate(SIGN[c]): w(i - 11, h + 1, j - 1, b)
    for j, row in enumerate(NOOKS[k].split('|')):
      for i, c in enumerate(row):
        for h, b in enumerate(SIGN[c]): w(i + 2, h + 1, j + 4, b)
""")
  swap("            if (v == 12 or u == 9) and abs(u) > 1: w(u, 1, v, 'rail')\n",
       "            if (v in (-6, 12) or abs(u) == 9) and abs(u) > 1: w(u, 1, v, 'rail')\n")
  swap("  for k in range(STOREYS): flight(k, fl(k), range(4, 7), -3)\n", """  for u in rng(9):
    for v in (10, 11, 12):
      if (v == 12 or abs(u) == 9) and abs(u) > 1: put(u, fl(12) + 1, v, 'rail')
  fill(rng(1), [fl(12)], (13, 14), 'purpur')
  for k in range(STOREYS): flight(k, fl(k), range(4, 7), -3)
""")
  # 10. (after the reading) the rubble: no pits. Every column near the walls has one stone or two, and further out none
  # or one, so that nobody who leaps down or steps off a ledge sits between stones that he cannot climb
  swap("""      high = (3 if r < 17 else 1) * (mix(u, v, 9) < (62 - 2 * r + 12 * step))
      for h in range(1, high + 1 - mix(u, v, 3) % 2):
""", """      more = int(mix(u, v, 9) < 62 - 2 * r + 12 * step)
      high = 1 + more if r < 17 else more * (1 - mix(u, v, 3) % 2)
      for h in range(1, high + 1):
""")
  # 11. the ways and the pillars beside them follow the ground: the way to the Stack goes over the hill in it
  swap("      if (x, TOP, z) in B or crest(x, z) != TOP: continue\n",
       "      if (x, TOP, z) in B or crest(x, z) is None: continue\n")
  swap("      elif d <= 2.4 and mix(x, z) < 88: B[(x, TOP, z)] = 'bricks'\n",
       "      elif d <= 2.4 and mix(x, z) < 88: B[(x, crest(x, z), z)] = 'bricks'\n")
  swap("        if any((x + p, TOP + 1, z + q) in B for p in (0, 1) for q in (0, 1)): continue\n",
       "        if any((x + p, crest(x + p, z + q) + 1, z + q) in B for p in (0, 1) for q in (0, 1)): continue\n")
  swap("              B[(x + p, TOP + y, z + q)] = 'pillar'\n",
       "              B[(x + p, crest(x + p, z + q) + y, z + q)] = 'pillar'\n")
  swap("B[(x, TOP + own + 1, z)] = 'rod'\n", "B[(x, crest(x, z) + own + 1, z)] = 'rod'\n")
  # 12. the Stack: over each door to a ledge a light as wide as the door, and no half window beside its middle
  swap("        for h in (1, 2, 3): w(u, h, 9, AIR)\n",
       "        for h in range(1, 6): w(u, h, 9, AIR if h < 4 else 'glass')\n")
  # 13. the Fork: a door as wide as its stair and framed, as in the other three
  swap("  for u in rng(2): fill([u], range(5, 10), [8], AIR)\n", "  portal(8, 'dark', 'pillar')\n")
  # 14. the Archive: another place on each storey, and in the hall and on the last three storeys one too
  swap("def archive():\n", """DESKS = [                                # r 5 to 7, from the well to the wall; t -3 to 3
  '.......|qq...bb|q....bb',            # the hall: what came up the stairs and was never carried further
  '.t.e.t.|.h...h.|.......',            # one reads out, two write
  '..h.h..|.TtTtT.|..h.h..',            # the long table
  '.......|BBB.BBB|th.zzzB',            # a study behind shelves
  'qq...yy|..TTt..|...h...',            # here books were bound
  '.......|th..uU.|...zzz.',            # one who slept beside his work
  '..h....|.TTTTT.|.tTTTt.',            # the great table, for maps
  '.......|hT...Th|.t.e.t.',            # two who did not agree
  '..BeB..|..zzz..|t.zzz.t',            # the Tally, in a niche of books
  '.......|yy.b.qq|.......',            # cloth, oil and boards for the next books
  '.......|.hTtTh.|..zzz..',            # the last table, for two
  '.......|p.zzz.p|..zzz..']            # nobody writes here; one looks out
def archive():
""")
  swap("""    if 0 < k < 9:
      sput(s + 1, 0, f + 1, 5, 'lectern'); sput(s + 1, 2, f + 1, 5, 'table'); sput(s + 1, 2, f + 2, 5, 'candle'); sput(s + 1, 3, f + 1, 5, 'chair')
""", """    for j, row in enumerate(DESKS[k].split('|')):
      for t, c in enumerate(row):
        for h, b in enumerate(SIGN[c]): sput(s + 1, t - 3, f + h + 1, 5 + j, b)
""")
  return p
```
<!-- END AMENDMENT -->

Why each of them:

1. Four free cells over each step: the hole in the floor above is one row
   longer.
2. The crown: landings of 5 by 5, not 3 by 3; the gallery is 17 cells wide
   between its parapets, not 13; the posts stand in the parapet.
3. The Archive: its three stages are 23, 21 and 19 wide, not 23, 19 and 17,
   or the flights of the top one cannot have more than 3 and 4 cells. Its
   stairs begin on the west side and not on the north: the first flight is
   seen from the door, the last one ends where the stair of the crown begins
   (in the program that one hung over it, with a passage of one cell), and no
   shelf stands behind the door any more. The balconies moved with them, from
   storeys 3 and 7 to 4 and 8, and still look at the middle of the stage. The
   planks lie on the sides 2 and 0: that on side 1 ended over the balcony, so
   that a step off it fell 32 blocks and not 96. The door is as wide as its
   stair and framed (`portal`); it had left one pane of a window over it.
   Those who wrote have a chair.
4. The Fork: the gallery reaches to the ends of the blades; the horns stand on
   the gallery, not on a rail. And ROOMS, which is an addition and answers to
   point 5 of the lead: its twelve storeys were empty and all alike. "Some to
   sing" (the log) lived there. It is `sing()` in the amendment and `rooms`
   in tower_fork.rs; without that one call the tower is as empty as before.
5. The Garden and 6. the Stack: no tree before a stair, doors as wide as
   their stairs, wide crowns. 8. and 9. are the second writer's: see part 2.
7. The island: 15 of its 32 End Rods hung one or two cells over their broken
   pillar in the air. Each stands on its pillar now.
10. to 14. are those of part 3.

What the checks of the program say after it (all 14 points): 376 ends of
stairs with 4 free cells at least (5 in most), 4 over each step, all storeys
reached, no trap, light on the way as before, every plank a clear fall of 96
to 100, no stone of a ruin over `h` 40, as many sections as before, all in the
box of 14 to each side but for the steps and lamps of the grand stair. Her two
circles have the same room as before (21.5 and 15.8 blocks). Steps from door
to glass: 209, 283, 185, 139 (227, 286, 186, 140). The crystals of the Garden
and the Stack are seen from the arrival by 42 and 38 of 100 parts (52, 47):
the parapets are wider. Under `h` 40 the blast changes 2,493 to 3,273 cells
(7 ticks at 500 a tick, as in the design), and each blow 113 to 778.

```text
          whole             after the blast   after her blows
archive   e16e1d2edcb6d327  1ead217bb57f57f5  96d12161dfa693e4
fork      44b3110094b5a8e4  6a9b62b78484b527  4d41242c1e785c3c
garden    aea46bdaf8127068  ac74e28e10128621  d7473a5b0a36f6ed
stack     c111c063a045e686  0ee6a09b556a2d29  db8f177421062156
island    97485e03b1c10f5a  (`dress_stage()` alone, in the layers of the world)
harbour   f42fe40cee54e28b  as in the design
```

#### Points 8 and 9 of the amendment, and why

The towers were drawn and looked at, storey by storey and from outside.

8. The Garden: from storey to storey its slanting sides jumped in and out, so
   that its posts did not stand over each other and its stairs had 4 cells at
   one end, and the four leaves under the crown floated beside it. The slant
   is the same on all storeys now (`SLANT`), each corner has its post, the
   leaves grow out of the slanting sides, and before the bed of the one free side
   stands what those who planted have left: a table for two, pots and
   barrels, wood, a long table; on the last storey the rule, with a chair on
   each side.
9. The Stack: beds, chairs and barrels stood over the holes of the stairs,
   each house was blind on one long side, the corner beside the door of the
   ledge was empty in all twelve, and rails ended in the open. All mended:
   `NOOKS`, windows in both long walls, rails round the ends of the ledges,
   and the roof of the last house is a ledge of its own.

#### Part 3 (after the reading): five reports, all five true, all mended

Nothing was compiled. Each report was first looked for in the program and in
the Rust text, and each was there as it was told.

- **Pits in the rubble** (`tower_wreck.rs`, `rubble`; point 10). Counted with
  `traps`, the ruin on the rock with all that stands on the island: 21 columns
  beside the Stack after the blast, 27 and 32 with three sixths struck, 38
  after all six, and one at each of the three others. Now none anywhere. Near
  the walls (`HEAPED`, 17 blocks) lie one or two stones on every column,
  further out none or one. The test `r643_nobody_is_shut_in_between_the_stones
  _of_a_ruin` walks outward from every column and holds each look against
  each; run on the old rubble it fails. It does not ask for "one or two high"
  in so many words, as the report had it, because the steps of the grand stair
  lie within 17 blocks too and are three high.
- **The way to the Stack broke off at a hill** for 18 blocks, and a pair of
  pillars was buried in it (`stage_island.rs`, `pave`, `line_way`; point 11).
  Ways and pillars follow the ground. New test: every way is whole from the
  round place to its end, and nothing on the island lies in the rock.
- **Half a window over the doors to the ledges of the Stack** (`tower_stack.rs`,
  `ledge`; point 12): a light as wide as the door. New test.
- **The door of the Fork** (`tower_fork.rs`; point 13) is `doorway` too. New
  test in `stage_proof.rs` for all four towers: each of the seven lanes of a
  grand stair leads through the door, under one lintel. The old one, which
  counts five cells behind the head, ended before the door of the Fork.
- **The storeys of the Archive were all alike** (`tower_archive.rs`, `DESKS`;
  point 14). There is another place on each of the twelve. They are NOT those
  of the report but drawn again from it, for three reasons: its lecterns at
  the well would have faced along the wall and not their reader (`front_of` in
  `stage_paint.rs`: the rail of the well is in the way), so each has two free
  cells on the side of its reader now, with a test of its own in
  `stage_paint.rs`; its storeys 9 to 11 held two or three things in a room of
  17 by 17; and the table of its storey 3 stood in the gap between the
  shelves. Looked at storey by storey. The Tally stays at (0, 69, -5), in a
  niche of books. All storeys are reached and there is no trap.

What was run: the amended program (376 ends of stairs with 4 free cells at the
least, all storeys and the glass reached, no trap in any whole tower, light on
the way at least 3 in the Archive and the Fork, 7 in the Stack), and `READER`:
the four towers, the eight ruins and `dress()` of the Rust text come out cell
for cell, and all tests of the drawing files pass in it, the new ones too. Not
run, for want of a compiler: the facing of the lecterns through `front_of`
itself (worked out with a copy of its rule) and everything that needs a
`Section`. The numbers in `r643_a_lid_holds_every_block...` are worked out by
the program: 18,121 and 20,235 blocks of Archive and Fork, 4,036 cells on the
island, of them 2,199 in the place of rock.

For R644: a blast changes up to 3,273 cells under `h` 40, still 7 ticks at 500
a tick; a blow at most 778.

### 22.9 The gates lie in the floor (R673, 28 December 2026)

The owner, on the exit of the End: "the sides of the portal blocks should never be exposed like that. It should be
submerged". An End Portal is a thin sheet since R662, so one that lies on a floor is seen from under. All portal cells of
this design lie in the floor now, one layer lower: the gate home and the old gate of the harbour, the three gates of the
stage, and the exit on the old island (`EndExit`, which sinks in older worlds too). In the program of section 19:

- `gate`: `B[(x0 + x, y, z0 + z)] = 'portal' if max(abs(x), abs(z)) < 2 else floor`, and nothing at `y + 1`
- `dress_stage`, the two exits: the nine cells at `TOP + (inner != 'portal')`
- `new_harbour`, the exit: the nine cells at `G` and not at `G + 1`

`port_hash` with these and the amendments above: the island `05095dae2a070c1f` (before `97485e03b1c10f5a`, reproduced),
4,009 cells; `new_harbour` `20678657cc2cb633` (before `e63d92b2e344acb0`, reproduced), 34,436 cells. Where the old gate
is not open yet the ground of the place lies in its frame.

## 23. Her look, drawn anew (R649)

The owner, 27 December 2026, 19:43, newer than sections 6.1, 6.2 and 20, so where they differ this section holds:
"I think the dragon's appearance is too bland. Too 2011... Too Skyrim... I was envisioning a being that refuses to be
made into blocks. It should have features inspired by real reptiles/dinosaurs, but also a magical vibe that becomes
apparant only in phase 2."

**She is the one thing in this world without a box and without a pixel.** Her body is curved, her skin is worked out
for each pixel of the screen, and no picture of a pack is on her. The crystals, the figures of the Endermen and the
fireballs stay as R641 has them.

### 23.1 The model

`look/she.py` (shape), `look/skin.py` (phase one), `look/night.py` (phase two), `look/pen.py` (the painter) and
`look/place.py` (five pictures) are the model, as section 20 was for the boxes. Every figure is our own (APPROX).

- **Head**: the long low skull of a spinosaur with a notch before the tip, 25 and 23 teeth a side of many lengths that
  show when the mouth is shut, a heavy brow, a thin crest swept back to a point, amber eyes with an upright slit.
- **Neck** in an S with quills on the nape, **collar** of a frilled lizard behind the jaw: folded to the neck in phase
  one, open in phase two.
- **Back** with the scute rows of a crocodile, two of them, that become one blade on the tail; plates across the belly;
  rings on the tail and a leaf at its end.
- **Wings**: one finger carries all of the skin, as with a pterosaur; three small claws at the wrist. There are no fore
  legs: on the ground she lies on her folded wings. The hind legs carry a **second pair of wings**.
- **Colours**: dark blue green above, ash and bone below, ochre and rust on crest, collar, throat and wings.

### 23.2 What moves it

`DragonPose` keeps its fields and their meaning for the fight, with these additions to what they show:

| field | shows |
|---|---|
| `anger` | the night, 0 to 1: at 0 the animal, at 1 all of 23.3. On its way it runs over her from the heart to snout, tips and tail |
| `doors` | the ribs before the heart swing aside and the glass over the breast parts |
| `shine`, `beat` | the heart: at `shine` 0 a dim ember behind the ribs in phase two and nothing in phase one, at 1 the brightest thing on her |
| `white`, `glow` | as before: all of her white before the end; light out of the seams at the cry |
| `face.jaw` | the jaw, 35 degrees |
| `face.corners` | the line of the mouth rises toward the eye |
| `face.lids` | the LOWER lid rises, and the slit of the pupil opens from 0.16 to 0.42 |
| `face.bow`, `face.tilt` | as before; with `bow` the upper lid sinks |
| `fore`, `fore_out` | nothing any more; the fields stay, since the fight writes them |

For her two last pictures she is an animal again: `anger` is 0 in defeat, in the cry on the ground and in the smile.
**The smile**: a long snout seen from the front hides both eyes and mouth, so she turns her head aside and looks at him
with ONE eye, as a bird or a lizard does. The cry in the air at the end by arrows is at `anger` 1.

### 23.3 Phase two

The skin is glass and there is a night in it: stars and mist that stand still while she moves, a rim of teal, blue and
violet, light that runs along the seams of the scales away from the heart. Her bones are a fossil of light. The skins of
the wings are curtains of light that hang from the bones and have no edge. Scales come loose and hang in the air behind
her. **All of it is cold; only the heart, the throat and what is near the heart is magenta**, so that one knows where to
strike.

### 23.4 How it is drawn

- **One mesh, made once.** `DragonMesh` makes the points of the rest pose: a place in the frame of a joint, the normal,
  the way along the body, two measures in blocks, a colour, a kind, one number more, and which joint it hangs on, with a
  share to the next one. Shifts for the collar, the quills, the lips and the lids stand beside it.
- **Joints on the GPU.** Each frame sends some 120 joints and a few numbers and not one triangle. The vertex shader puts
  a point between two joints. So the body bends and nowhere shows a hinge.
- **`dragon.wgsl`** has the skin of an animal and the night. The seams of the scales fade out where a scale is smaller
  than two pixels.
- Three draws: what is solid with depth; after the translucent sections, added to the picture, the bones (pulled toward
  the eye by the depth of the body, on the same line of sight) and the curtains.
- Without a GPU her triangles take one colour each from the same mesh, without seams, stars and curtains. The two ways
  are no longer the same picture for her, and the README says so.
- She is lit by the light of the End, but never darker than `HER_LIGHT` of the pictures.

### 23.5 What the fight took from it (R649, the join with R645)

- **One place for the poses.** `DragonPose` has nine of them now: `DEFEAT`, `SMILE`, `LYING_CRY` and `HANGING_CRY` stand
  beside the five. The fight goes over into them, and `dragon pose` shows the same.
- **The order of the smile is turned over.** From before her the snout hides eyes and mouth. Lid and corner would have
  risen where he cannot see them, and the head would have turned when she is nearly white. So the turn comes first, and
  all of it is there at 216, two ticks after she begins to turn white.
- **Both cries** are the drawn ones: the head comes from the pose and follows him to a side only. On the ground the light
  breaks out of her too (`glow`), and her wings stand up behind her.
- **In the fall** her wings lie back along her body. The old numbers swept them ahead, past her head. Her legs trail.
- Heart over the ground 1.2 and snout 9.42 before it, 0.29 over it: `DragonFrame::RESTS` and `DragonFight::SNOUT` are the
  one place for these. The ground has to bear her 3.9 blocks behind her heart as well, where her hips are.

## 24. After the first fight

The owner, 28 December 2026, after his first fight: "It's so awesome! Thank you!!!" What he then asked for is newer than
all sections before, so where they differ this one holds. The figures of 6.3, 6.4, 7.2, 7.3, 10.3, 10.4, 10.6, 11.1,
11.4, 12 and 20 that change are changed there; the units in 15 stand as they were written.

### 24.1 Her size (R700, R701)

"The dragon should be mucher larger." She is **two and a half times as large: 70 blocks long, 65 across, her head
8.2**. Her heart alone is twice as tall as he is. The figures of 6.1, 6.3, 6.5, 6.6, 8.1, 8.2, 11.4 and 12 are changed
there. In 6.4 the wind of her wings reaches 34 blocks in place of 24, and in 11.1 she hangs 45 layers over the middle
in place of 30 and comes from 45 blocks before his look in place of 24. Every figure here is our own (APPROX).

**Why not two times, and why not three.** All three fly (worked out with the whole flight, on the real stage):

| | 2 | **2.5** | 3 |
|---|---|---|---|
| across, long, head | 52, 56, 6.6 | **65, 70, 8.2** | 77, 84, 9.9 |
| room between two towers beside her wings | 52 | **40** | 27 |
| her inner and her outer ring | 39, 143 | **34, 150** | 27, 156 |
| legs that lead over to the other ring | 39 of 100 | **32** | 24 |
| ways from her rings to a ruin at once | 76 of 96 | **72** | 69 |
| choices without a way in, first and last part | 13, 24 of 60 | **15, 21** | 17, 26 |
| ticks at a sprint to get out of her way | 10 | **12** | 14 |

At two times she is large on paper and hardly on the screen: from the ground her rings are 80 blocks and more away. At
three her inner ring is so narrow that she turns on the spot over the middle, she fits between two towers only in the
very middle, and the roar would have to come so early that a pass drags. At 2.5 there are 20 blocks beside each wing,
and seen from the foot of a tower she is as long as its upper half.

**One number.** `DragonFrame::GROWN` (2.5). The model of 23.1 and all of its measures stay as they were drawn, in
blocks of the model (`DRAWN`, 1.5 / 16 to a unit); `UNIT` is that times `GROWN`, and by it go the joints, the 28 balls,
snout and eyes, the height at which she rests. The mesh is not made anew: the axes of the joints are 2.5 long, and the
shader gets the length of a block of the model in `look.time.y`. Only the scales are finer than the model has them
(0.08 for 0.125): a large animal has more scales and not larger ones, and by them one sees how large she is. What
shines on her reaches 2.5 times as far.

**Her flight.** `Leg` and all rules of 20 stay. New is one question more: do the tips of her wings keep 3 blocks from
every wall that reaches up to them (`Skyline::clears`)? Before, only her heart was asked for.

| | before | now | why |
|---|---|---|---|
| rings from the middle | 52, 124 | 34, 150 | her wings pass the towers by 6 blocks inside and 10 outside |
| tries to change the ring | 8 | 16 first, every other time | few legs between two towers have room for her wings |
| cruise, first pass | 0.95, 1.35 | 1.2, 1.55 | or she would look slow; not 2.5 times, or nobody could follow her |
| a beat of her wings | 28, 22, 18 | 40, 31, 25 | large wings beat slowly |
| keeps from him, from one in a tower | 40, 30 | 50, 34 | her wings reach 32 |
| a glass throws her out by | 4 | 9, two of three of it up | outward there is a tower |
| round a ruin: reach, first height, lowest | 15, 40, 24 | 40, 47, 30 | below |
| she gathers for a pass at | 84, 46 | 108, 56 | a line of 62 blocks needs the room |
| ways in that she tries | 24 | 48, every other one in a wide bow | near a ruin fewer hold |
| climb, breaking off | 38 by 15, 40 by 20 | 45 by 18, 50 by 25 | |

**A ruin.** On her old circle half of her flew through its crown (in 59 to 114 of 150 ticks). Now she goes round it at
40 blocks and 48 degrees of bank, so that the tip of her inner wing comes to the wall at each blow and rakes it.

**What she does with herself near the ground** (`Room`, asked for now, in 4 and in 8 ticks). By the blocks under her
wings she beats them less deep, banks less and lifts her nose less, and draws up her legs. Her wing tips are swept
back: the ground is asked for 11 blocks behind her heart too, and when her nose is up they sink, which is counted in.
Beside a ruin she lifts her wings over it (`RAISED`). **Her tail lies on the way that she has come**: 43 blocks long,
it would lie in the ground behind her else as she climbs. Rays for the land go in five lanes, 3.8 blocks wide and 1.8
under her heart, where there was one.

**Is it as fair as it was?** He whom she comes at has no less time for anything than before:

| | before | now |
|---|---|---|
| the plates open, then the roar | 54, 30 ticks before | 64, 40 |
| her heart over his feet | 2.0 | 3.8 |
| straight hit, brush, gust: from her heart to his body | 1.6, 4.8, 9 | 3.1, 7.2, 11.4 |
| so far he has to be off her line, to be clear of the brush | 1.5, 4.8 | 2.1, 6.8 |
| after the roar he may still wait before he sprints clear of the hit | 22 ticks | **30** |
| the same at a walk; creeping | 20; 4 | **28; 5** |
| before he sprints clear of the brush too; at a walk | 10; 5 | **13; 5** |
| the ball that an arrow has to meet | 1.1 | 2.2 |
| the ball of the blow by hand | 1.0 | 3.0: anywhere in her open breast |
| time for the blow, he in her way, first to last part | 188 to 156 ms | **212 to 181** |
| time for the blow, he beside it (2, now 3.8) | 231 to 188 ms | **238 to 194** |
| he walks on; runs on and never heeds the roar: struck straight | 24; 16 of 100 passes | **25; 18** |

The times are played out tick by tick, he from rest. Who stands is dead, who runs on is brushed but for the few whose
way lies along hers, who changes his way after the roar goes free, and who creeps just gets out of her way: as before.

**Why the straight hit is 3.1 and not 2.5 times 1.6.** At 4.0 she killed one whom she passed by more than a block. Her
belly is round: at the height of his head it is 1.75 blocks wide to each side and he is 0.3, so she touches him from 2.1
blocks beside her way on, which is 3.1 from her heart. At 4.0 one who walked on was struck in 49 of 100 passes, one who
ran on in 32, and nobody could creep away. The ball of the blow went from 3.5 to 3.0 with it, or a click with his back
to her would have counted for one who stands under her flank.

**The passes** (`check_passes` with these figures, on the real stage with all that stands on it, 30 each):

| he | parts lost | from pass to pass | from choice to meeting | the line | broken off | no way, she spits |
|---|---|---|---|---|---|---|
| stands | 0; 5 | 14.0; 10.9 s | 7.8; 6.6 s | 39; 39 ticks | 0; 0 | 5; 8 |
| walks | 0; 5 | 14.9; 14.9 | 7.3; 7.5 | 37 to 48; 38 to 39 | 2; 2 | 0; 5 |
| runs | 0; 5 | 16.0; 13.6 | 7.6; 6.9 | 32 to 40; 34 to 39 | 4; 3 | 0; 1 |
| runs and turns | 0; 5 | 16.1; 15.2 | 6.9; 6.5 | 35 to 39; 33 to 45 | 11; 18 | 1; 2 |

With the old figures on the same stage: 11.7 to 18.9 s from pass to pass, 5.5 to 7.9 to the meeting, 26 of 240 broken
off and 28 given up; now 40 and 22. A turn of 6.0 degrees at the most in both.

**Does she cut through anything?** Her whole body was flown along her legs, a seventh of the points of her mesh, tick
by tick, against every block of the stage:

- On her circles (2,673 ticks) and in her coming (282): nothing, never.
- At the four ruins: nothing but the tip of one wing, in 12 of 1,097 ticks, a block deep. That is the rake.
- In the passes, 22,132 ticks: a ruin once, with one point of a wing; the ground in 5 ticks, by 0.3 blocks at the most.
  **She grazes small things**: the pillars, lamps and trees that stand within a block of her flanks, and the arch of
  the arrival, in 8 of 1,000 ticks and with 34 of the 2,757 points at the most. In the old size, whose only question
  was her heart, she was in something in 57 of 1,000 ticks, with up to 170 points.
- As she falls she comes to stand on her snout: her heart is 27 over the ground at the last (2 before: her head and
  neck were in the rock). The wreck begins on the ground all the same, and on
  the hill when she lies on one.

**The clock of a crystal.** With 536 ticks from the glass to her first blow she is there on time in 24 of 24 runs and
never nearer to the crystal than 85 blocks before the blast; with 360, as 24.2 has it, on time in 24 of 24 too, and
never nearer than 54. From 378 of 384 places of her rings she is at a ruin in 300 ticks at the most, from the others in
433.

**Her end by arrows.** She hangs 81 layers up (56 before), so high that she still falls for 33 ticks until her head
strikes. The tumble rises by 22 layers, or she would roll with her wings in the ground. From six random places her tail
or a leg is still in the ground or in a hill in 3 to 19 of the 250 ticks (20 to 34 before).

**Her end by hand.** He is thrown 27 blocks and out from under her wings; she ploughs 34. Nothing of her comes nearer to
his eye than 3.4 blocks until tick 44, as before, and 3.2 when she lies down before him. **Before his eyes** the tip of
her snout is 2.6 blocks away and, on even ground, 2.1 over his eye. For the smile she lays her head down nearly to the
ground, and her face fills two thirds of what he sees; for the cry her head comes down toward him from 10 blocks over
him. Has he turned his back, she drags herself round him in a bow of 24 blocks, and her neck stays as it lies: it would
have brought her head to his very eye else. On both ways to him she looks ahead and not at him, for a head that follows
him swings through his eye (it came to 1.6 blocks from it on the first way, and through it on the second one). Right
before him she finds room in 44 of 100 places (65 before), on some side of him in 85 (91 before); else she lies as high
as his eye, as ever.

**The picture.** The near plane (0.05) cuts nothing: in every pose on the ground the nearest point of her is 3 blocks
from his eye. In a pass that only brushes him he sees her belly go by overhead. All layers of her together are 0.14 of
his picture at 30 blocks, 0.4 at 15 and once the whole of it as she passes (0.02, 0.08 and a half before), and 0.2 in
the smile (0.08). The most lasts for half a second. It was not timed on a card. **The fog**: it is the tip of her tail
now that must not be lost in it, so she is drawn nearer from 192 blocks on at 16 chunks (`nearer_by`; 217.6 before),
and all lights on her go with her.

**What it costs a tick.** The choice of a way asks 48 sides in place of 24 and five lanes in place of three: some 1 ms
once in 14 s by the count of its steps (to be measured), laying it anew 0.1 to 0.5. The room under her wings is 21
questions for the height of the ground.

**Saves.** Nothing of her flight is saved, and no form of a save has changed. A world in the middle of the fight opens
with her on her new ring, from which she goes on to a ruin that waits, or with her where she gathers for a pass. A
crystal whose clock runs goes on.

**The programs** stand beside the units as those of 23.1 did: `look/fly.py` (the ways, with the figures of the code),
`look/her.py` (how she holds herself), `look/body.py` (her whole body against the blocks), `t5`, `t7`, `t11`, `cuts2`,
`ends`, `ends2`, `blow` and `sizes`. Section 20 is the flight of before and stays as it was written: whoever changes
`GROWN`, `RINGS` or a figure of a pass there changes it in `look/fly.py` too and runs these.

### 24.2 The push and the blast (R702, R703)

"Upon breaking the glass, and the crystal begins to fall, then after ten seconds it should push you off of the tower if
you are still there. To teach the player that there is no fall damage. They should land close enough to take five hearts
dmg or enough dmg to put them on half a heart. The explosion should be sort of shaped like when in Luke destroys the
Death Star. The sound should be sort of like the warden ranged attack sound. The damage type received should be "magic"
meaning that armor will offer now counter to it. Only the resistance status effect will." And a little later: "Keep the
thing where the towers fall like that...." So 7.3 stays; only its clock begins sooner.

**One tower, tick by tick** (from the glass): 76 the crystal strikes the floor, 175 a charge is drawn in, 180 the wave
sets out from the floor of the well, 200 it comes out at the top, 272 to 291 he lands, 267 the second charge, 300 the
blast, 304 its ring is over him, 306 the top of the tower lets go, 360 her first blow at the earliest, 510 the ruin is
down. `Tower::SURGES` and `Tower::BLAST` are the two constants; everything else counts from them.

**Why 300.** From the crown he falls 73 to 92 ticks. The blast has to come soon after the last of these, so that nobody
runs out of its reach, and not before he has stood on the ground for a moment and found himself whole: 9 ticks at the
least and 28 at the most, and 4 more until the ring is there. A sprint takes him 9 blocks in that time.

**The push** (`surge.rs`, `thrown.rs`).

- **Who**: whoever is in the crown of that tower at 200 (`TowerSite::crown`, from the gallery up, with planks, stairs,
  rim and what he has built on it), in a boat too, in Creative too. Not one who flies or glides, no spectator.
- **Not one on the stairs inside.** The wave goes past him in a railed well, and round him are walls into which it could
  only throw him. He sees it go by, the stones shake, and the blast finds him there. He has not made the mistake of
  staying but of taking the stairs, and learns that from the blast.
- **How**: 0.8 blocks a tick up, some 5 blocks high, and outward by 0.09 of the way that is left in each tick. That is
  just what the air leaves of a single push, so it looks and feels like one; but because the speed is given anew before
  each step, a parapet over which he has to be lifted does not end his flight, and whichever way he steers he comes down
  where he shall (0.3 blocks beside it at the most). For its first 10 ticks the wave lifts him anew when he comes down
  on something, and water that he has poured out up there does not hold him either. He may turn and look as he likes.
  Wings, a boat, an ender pearl that takes him 8 blocks away, her wreck by command, and later water too end it.
- **Where to**: 27 blocks from the middle, 16 from the walls, straight outward from where he stood. If that is a wall or
  less than 14 blocks from the edge, the next of 24 directions to either side. Each is flown in thought first
  (`way_off`), with his own body, through the blocks that are there. A way on which something holds him for more than 4
  ticks is taken only when there is none better, and when none leads off, since he has walled himself in, he stays.
- **Worked out** with the program below, from each of the 2,149 places on the four crowns where one can stand: a way
  from every one of them, straight outward from 1,724, turned by 75 degrees at the most, ten directions tried
  at the most; nothing holds anybody for more than 4 ticks; all come down on the ground or on
  a pillar beside a way (15 of them, up to 7 blocks high). The same from random places in the cells with a sprint in the
  air into random directions: 957 of 957.

**The harm.** 10 points, or as much as leaves him 1 point, never more, kind `Magic`, whole up to 37 blocks and evenly
down to nothing at 40. What the code does with it: `Magic` goes past armour and past a shield, it is scaled by the
difficulty only when a creature has cast it, and Resistance takes its 20 of 100 a level. Protection would have taken up
to 64 of 100 from any magic; since the owner wants "only" Resistance to help, the source of this one says that it goes
past enchantments too (`DamageSource::past_enchantments`). Yellow hearts are spent first. It never kills: so a totem is
not used up either. It comes when the ring is over him: `run_blasts` lets it run at the speed of the ring that is drawn
(`BURST_SPEED`). The push of the blast is as it was.

**The look.** A white flash, 0.85 within 40 blocks, gone after 6 ticks and not after 12, or it would hide what follows;
the blaze, two round lights of 40 and 110 blocks behind the tower, which stands black before them for a second; and the
ring: white and 1.8 blocks wide, round it a light of 7 blocks, behind it a mist, all in one plane that leans by 6.5
degrees (`BURST_LEANS`), begins 3 blocks over the floor of the well and rises by 0.06 of its radius. So it passes 6 to
12 blocks over the feet of whoever was thrown, on every side of every tower, and stays over the ground nearly
everywhere. It runs over the whole stage, 240 blocks in 34 ticks, and each of the four towers shows it from another
side. 140 sparks shoot out nearly level, the fastest ahead of the ring for 7 ticks. All of it is `GlowBatch`: some 4,200
triangles at the most, for a second. One flash, no pulse.

**The sound.** The blast is the Warden's boom alone, at the pitch at which it was recorded; it was at 0.7 together with
an explosion as loud as itself, and one did not hear what it was. The charge before it is the Warden's too, 33 ticks,
and rises until the tick of the blast. The wave has the same charge, shorter and higher, so that one knows it the second
time, and comes out as a gust; the same gust passes with the ring. Worked out with the clips: at 27 blocks the peak is
1.3 for some 2 ms.

**Saves.** The record keeps its form. A clock that runs goes on with what is left to 300. One of an older build that
stands at 300 or later keeps the ticks that were left to it then. One at 76 to 299 cannot be told from one of today and
is 176 ticks shorter; if it stands past 200 there is no push. A ruin that waits is not touched. The flight and the ring
are not saved: who quits in the air falls straight down, and who quits in the four ticks after the blast is spared.

**What it does to the rest.** She has 360 ticks and not 536 from the glass to her first blow; `shy` holds it (20). She
spits one salvo at him who leaps and not two (6.4). The first knobs: he lands too near or too far, `COMES_DOWN`; he
cannot see that he is unhurt, `BLAST` later by some ticks and `BLAST_WHOLE` with it.

<!-- PROGRAM PUSH -->
```python
import collections, math
WIDE, HIGH, PULL, LIFTS, STOPS = 0.3, 1.8, 0.08 * 0.8, 10, 4      # his body, the End, the wave
NO_WALL = {'air', 'carpet', 'rug', 'candle', 'candle_dead', 'door', 'water', 'portal', 'brittle', 'flower'}
def solid(p):                            # the boxes of a cell; the glass of the crown is gone
  (x, y, z), b = p, B.get(p)
  if b is None: b = 'end_stone' if crest(x, z) is not None and y <= crest(x, z) else 'air'
  if b in NO_WALL: return ()
  if b == 'rod': return ((x + .375, y, z + .375, x + .625, y + 1, z + .625),)
  return ((x, y, z, x + 1, y + (1.5 if b[:4] == 'rail' else 1), z + 1),)
def near(lo, hi):
  cells = ((x, y, z) for x in range(math.floor(lo[0]), math.floor(hi[0]) + 1) for z in range(math.floor(lo[2]),
      math.floor(hi[2]) + 1) for y in range(math.floor(lo[1]) - 1, math.floor(hi[1]) + 1))
  return [b for p in cells for b in solid(p) if all(b[i] < hi[i] and b[i + 3] > lo[i] for i in range(3))]
def move(at, way):                       # collision.rs: up and down first, then the longer way
  lo, hi = [at[0] - WIDE, at[1], at[2] - WIDE], [at[0] + WIDE, at[1] + HIGH, at[2] + WIDE]
  bs = near([min(a, a + w) for a, w in zip(lo, way)], [max(a, a + w) for a, w in zip(hi, way)])
  gone = [0.0, 0.0, 0.0]
  for k in ((1, 0, 2) if abs(way[0]) >= abs(way[2]) else (1, 2, 0)):
    d, others = way[k], [n for n in range(3) if n != k]
    for b in bs:
      if any(b[n] >= hi[n] - 1e-9 or b[n + 3] <= lo[n] + 1e-9 for n in others): continue
      if d > 0 and b[k] >= hi[k] - 1e-9: d = min(d, max(0.0, b[k] - hi[k]))
      if d < 0 and b[k + 3] <= lo[k] + 1e-9: d = max(d, min(0.0, b[k + 3] - lo[k]))
    gone[k] = d; lo[k] += d; hi[k] += d
  return gone, [g != w for g, w in zip(gone, way)]
def fits(x, y, z):
  e = 1e-6
  return not near([x - WIDE + e, y + e, z - WIDE + e], [x + WIDE - e, y + HIGH - e, z + WIDE - e])
def fly(at, goal, up, steer=(0.0, 0.0)):  # the ticks, where he comes down, for how many of them a wall held him
  (x, y, z), speed, held = at, up, 0
  for tick in range(1, 200):
    gone, hit = move((x, y, z), ((goal[0] - x) * .09 + steer[0], speed, (goal[1] - z) * .09 + steer[1]))
    x, y, z = x + gone[0], y + gone[1], z + gone[2]; held += hit[0] or hit[2]
    if hit[1] and speed < 0:
      if tick >= LIFTS: break
      speed = up; continue
    speed = ((0.0 if hit[1] else speed) - PULL) * .98
  return tick, (x, y, z), held
def stands(name):                        # every place on the crown where one can stand
  cx, cz, _ = TOWERS[name]
  tops = {(x + .5, b[4], z + .5) for x in range(cx - 14, cx + 15) for z in range(cz - 14, cz + 15)
      for h in range(100, 122) for b in solid((x, TOP + h, z))}
  return sorted(p for p in tops if p[1] >= TOP + 101 and fits(*p))
def way_out(name, at, far=27.0, up=.8):  # the direction nearest to outward by which he comes down free
  cx, cz = TOWERS[name][0] + .5, TOWERS[name][1] + .5
  out, best = math.atan2(at[2] - cz, at[0] - cx), None
  for k in range(24):
    turn = (k + 1) // 2 * 15 * (1 if k % 2 else -1); a = out + math.radians(turn)
    goal = cx + far * math.cos(a), cz + far * math.sin(a)
    if shore(*goal) < 14: continue
    ticks, p, held = fly(at, goal, up)
    if math.dist((p[0], p[2]), goal) < 2 and p[1] < TOP + 20:
      if held <= STOPS: return ticks, p, turn, held
      best = min(best or (ticks, p, turn, held), (ticks, p, turn, held), key=lambda w: w[3])
  return best
def check_push():
  for name in TOWERS:
    ways = [way_out(name, at) for at in stands(name)]; ok = [w for w in ways if w]
    print(name, len(ways), 'places, no way from', len(ways) - len(ok), '; ticks', min(w[0] for w in ok), 'to',
        max(w[0] for w in ok), '; turned by', dict(sorted(collections.Counter(abs(w[2]) for w in ok).items())),
        '; held at most', max(w[3] for w in ok), '; lands up to', max(w[1][1] for w in ok) - TOP - 1)
```
<!-- END PUSH -->

It wants the stage of 19 with the amendments of 22.2 and 22.9 in `B`, `crest`, `shore` and `TOWERS`. What it printed:
the figures above, and 73 to 92 ticks.
