# Cleanroom specification: Nether Fortress

Dec 2, 2026 · @Asger

## 1. Scope and provenance

This document describes the Nether Fortress of Minecraft: Java Edition: where it occurs, how its layout is grown from pieces, what it contains and which creatures appear in it. It is written in terms that do not depend on any programming language or engine.

**Roles.** This is the output of Gary, the describer in a cleanroom split. Robert, the implementer, builds from this document alone. Robert must not consult the game's code, decompiled code, mods or third-party reimplementations.

**Version described.** Java Edition from release 1.16 onward, the release in which fortresses began to share their placement grid with bastion remnants. The rules were then checked against a release with readable class names, which means 26.1 or later. Bedrock Edition differs in region size and odds and is not described.

**In scope.** Placement in the world, the growth procedure, the catalogue of pieces, the choice of pieces, construction rules, contents, and the rule that decides which creatures appear.

**Out of scope.** Cell-by-cell blueprints of the pieces (see below), the behaviour of spawners and of the creatures themselves, the bastion remnant, terrain generation of the Nether, and the commands and maps that locate a fortress.

**Inputs consulted.** First pass: two public copies of the wiki article on the Nether Fortress, and summaries of public bug tracker entries. Second pass: the game's compiled code for the fortress and its placement, and three data files (fortress settings, placement grid, chest loot), taken from a jar supplied by the user. The code was read as disassembly. No code is reproduced in this document, and the kind names in section 5 are this document's own.

**Status of the rules.** After the second pass, sections 3 to 8 are confirmed against the code and data unless a rule still carries the tag **(V)**, meaning: verify in the running game. Three things rest on public documentation alone, because they are decided outside the examined files: the second creature test of 9.1, the fortress that replaces a bastion in basalt deltas, and the way the vertical offset is drawn within its band.

**Cleanroom position.** Gary has now read the code. This document is the only thing that may cross to Robert. It states behaviour and measurements, not code.

**Blueprints.** Cell-by-cell blueprints of the pieces are still missing. Section 5 gives each piece by size, exits and features only. The blueprints can now be derived from the examined code and added as an appendix, which Robert needs before he can build pieces that match cell for cell.

**Wording.** "Must" marks behaviour required for a match. "Informative" marks context that Robert may ignore.

## 2. Terms

Every term below is used with exactly this meaning in the rest of the document.

| Term | Meaning |
| --- | --- |
| Cell | One unit cube of the world grid, addressed by three integers. East is increasing x, south is increasing z, up is increasing height. |
| Chunk | A column of cells 16 by 16 in plan, covering the full height of the world. Chunks tile the world. |
| Region | A square of 27 by 27 chunks, which is 432 by 432 cells. Regions tile the Nether. |
| Piece | One prefabricated part of a fortress, such as a bridge span or a corridor turn. |
| Kind | The type of a piece. Section 5 lists all kinds. |
| Box | The smallest axis-aligned cuboid of cells that encloses one piece. Public documentation calls it the structure bounding box. |
| Overall box | The smallest axis-aligned cuboid that encloses the boxes of all pieces of one fortress. |
| Family | One of two groups of kinds. The bridge family forms the open exterior. The corridor family forms the enclosed interior. |
| Exit | A fixed place on a piece where one further piece may be attached. |
| Chain length | The number of attachments between a piece and the start piece. The start piece has chain length 0. |
| Cap | The largest number of pieces of one kind allowed in one fortress. |
| Weight | A positive number giving the relative chance that a kind is drawn. |
| Stub | A short ragged end piece that closes an exit where growth stops. |
| Support | A column of brick below a piece, reaching down to the ground. It belongs to no box. |
| Start position | The cell at local coordinates 11, 11 of the chunk chosen for a fortress. |

## 3. Placement in the world

Each region of the Nether holds at most one large structure, which is a fortress 2 times in 5 and a bastion remnant otherwise.

1. **One site per region.** In every region, one chunk is chosen at random. The choice is a fixed function of the world seed and the region, so the same world always gives the same sites.
2. **Margin.** The chosen chunk never lies in the 4 chunks along the south edge or the 4 chunks along the east edge of its region. The site therefore falls in a square of 23 by 23 chunks, which is 368 by 368 cells. Each of the two chunk coordinates is drawn independently and uniformly from the 23 possible values.
3. **Fortress or bastion.** The site becomes a fortress with probability 2/5 and a bastion remnant with probability 3/5.
4. **Basalt deltas.** If a site drawn as a bastion lies in the basalt deltas biome, a fortress is built there instead. Fortresses are otherwise indifferent to biome.
5. **Start position.** The first piece is centred on local coordinates 11, 11 of the chosen chunk. Its box spans 19 by 19 cells in plan, from local coordinate 2 to 20 on both axes, so it reaches into neighbouring chunks. Before the vertical shift, its lowest layer is at height 64.
6. **Height.** After the layout is grown, the whole fortress is moved vertically by one offset so that its overall box lies between heights 48 and 70. The band is confirmed. How the offset is drawn within the band was not in the examined files. The first draft's reading stands as **(V)**: random within the room the band leaves, and bottom at 48 for a fortress taller than the band.

Consequences, informative:

- Two sites are never in the same region, yet a fortress can sprawl across a region border and meet a neighbouring structure.
- The lava sea of the Nether lies below the band, so bridges stand high above it on supports.
- Terrain is ignored. A fortress may hang in open air or lie buried in rock.

## 4. Layout

A fortress is grown outward from one start piece by attaching pieces to open exits until every exit is closed. The whole layout is decided before any cell is built.

Public documentation confirms the start piece, the two areas, the well room joining them, and the ragged or abrupt ends. The procedure below is confirmed against the code.

### 4.1 Growth procedure

1. **Start.** Place a plain crossing centred on the start position, facing one of the four horizontal directions at random. It is the start piece.
2. **Waiting list.** Put the start piece on a waiting list.
3. **Grow.** While the waiting list is not empty, take one piece from it at random, each with equal chance. For each exit of that piece, try to attach a new piece as section 6 describes. Every piece attached, other than a stub, joins the waiting list.
4. **Shift.** When the list is empty, apply the vertical shift of section 3.
5. **Build.** Build every piece as section 7 describes.

All random choices come from one sequence seeded by the world seed and the site. The same world must always give the same fortress.

### 4.2 Fit

A new piece is accepted at an exit only if both hold:

- Its box shares no cell with the box of any piece already accepted. Boxes may touch.
- Its box lies wholly above height 10, measured before the vertical shift.

The new piece is aligned so that its entrance meets the exit, facing away from the piece it attaches to.

### 4.3 Limits on growth

- **Distance.** An exit whose attachment point lies more than 112 cells from the lowest corner of the start piece's box, along either horizontal axis, receives nothing at all, not even a stub. The bridge or corridor simply stops.
- **Chain length.** A piece of chain length 30 passes nothing but stubs to its exits.
- **Caps.** Each capped kind stops being offered once its cap is reached. When no capped kind of a family has room left, exits of that family receive only stubs. The uncapped spans alone never keep a fortress growing.

### 4.4 The two families

- An exit of a bridge family piece draws its next piece from the bridge family.
- An exit of a corridor family piece draws from the corridor family.
- The well room is the main crossover. It is drawn as a bridge family piece, and its exit draws from the corridor family.
- The balcony junction is a second, rarer crossover. Each of its two exits independently draws from the corridor family 7 times in 8 and from the bridge family 1 time in 8.

Consequences, informative:

- A fortress has at most one well room, so its enclosed interior begins in one place. Bridges can reappear beyond the interior, but only at a balcony junction.
- A fortress in which the well room is never drawn, or never fits, has no interior at all: no chests and no wart garden.
- The limits make the horizontal extent finite: roughly 112 cells from the start in each direction, plus the length of the last pieces.

## 5. Piece catalogue

A fortress is assembled from 14 kinds of piece: 6 in the bridge family, 7 in the corridor family, and the stub. The kind names are this document's own.

Kinds, sizes, caps and exits are confirmed against the code. Sizes are given as width by height by length in cells, with length along the direction of travel from the entrance. Height includes the foundation layers under the floor.

### 5.1 Bridge family

| Kind | Size | Exits | Cap | Features |
| --- | --- | --- | --- | --- |
| Plain crossing | 19 by 10 by 19 | Ahead, left, right | 4, plus the start piece | Two bridges crossing at right angles, open to the sky. |
| Bridge span | 5 by 10 by 19 | Ahead | None | A straight open bridge with low side walls. |
| Fenced crossing | 7 by 9 by 7 | Ahead, left, right | 4 | A small four-way crossing under brick arches, with fences between the arches. |
| Stair tower | 7 by 11 by 7 | One, to the side, at the upper level | 3 | A small room with one entrance and steps of full bricks climbing to its roof. |
| Blaze platform | 7 by 8 by 9 | None | 2 | Three full-brick steps up to a small fenced platform with a blaze spawner at its centre. |
| Well room | 13 by 14 by 13 | Ahead, into the corridor family | 1 | A roofed hall with fenced windows and a well of lava at its centre. |

### 5.2 Corridor family

| Kind | Size | Exits | Cap | Features |
| --- | --- | --- | --- | --- |
| Corridor span | 5 by 7 by 5 | Ahead | None | A straight roofed corridor with fenced windows. |
| Corridor crossing | 5 by 7 by 5 | Ahead, left, right | 5 | A roofed four-way crossing. |
| Right turn | 5 by 7 by 5 | Right | 10 | A roofed corner. One time in 3 it holds a chest in the corner. |
| Left turn | 5 by 7 by 5 | Left | 10 | The mirror image of the right turn, with the same chance of a chest. |
| Corridor stairs | 5 by 14 by 10 | Ahead, at the lower level | 3 | A roofed flight of stair cells leading downward. |
| Balcony junction | 9 by 7 by 9 | Left, right | 2 | A three-way junction with a small fenced balcony looking outward. |
| Wart garden | 13 by 14 by 13 | Two, both ahead: one behind the stairs at the entry level, one from the upper landing | 2 | A hall with a stairway going up. Beds of soul sand planted with nether wart lie at the base of the stairs. |

### 5.3 Stub

| Kind | Size | Exits | Cap | Features |
| --- | --- | --- | --- | --- |
| Stub | 5 by 10 by up to 8 | None | None | A bridge that breaks off. Each lengthwise row of bricks ends at its own random length, giving a ragged edge. |

Notes:

- The caps add up to at most 14 capped bridge pieces and 32 capped corridor pieces per fortress, plus the start piece and any number of spans and stubs.
- One consulted page gives the box of the plain crossing as 19 by 11 by 19 and the cap of the stair tower as 4. The code uses 19 by 10 by 19 and a cap of 3.
- Left and right are fixed world directions, not the walker's own. For a piece facing north or south, left is west and right is east. For a piece facing west or east, left is north and right is south.
- Vertical offsets at exits: the exit of the stair tower lies 6 cells above its entrance level, the corridor stairs end 7 cells below theirs, and the upper exit of the wart garden lies 8 cells above the lower one.
- The start piece has no exit on its entrance side and nothing behind it. That arm of the crossing ends at the edge of its box.

## 6. Piece selection

At each exit, a kind is drawn from the exit's family with chance proportional to its weight, among the kinds that still have room under their cap. The procedure and the weights are confirmed against the code.

### 6.1 Procedure at one exit

1. If the distance limit of 4.3 applies, attach nothing and stop. If the chain length limit or the cap rule of 4.3 applies, go to step 5.
2. Make up to 5 tries. In each try, draw one kind from the family. Kinds at their cap are not in the draw. The chance of each remaining kind is its weight divided by the sum of the remaining weights.
3. A try ends without result if the drawn kind is the kind of the piece placed most recently anywhere in the fortress, and that kind may not repeat. Otherwise the drawn piece is tested for fit (4.2). If it does not fit, the try moves on to the next kind in the order of table 6.2 and treats it the same way, down to the end of that family's list.
4. On the first piece that fits, attach it, count it against its cap, remember it as the most recent kind, and stop.
5. If 5 tries bring no piece, attach a stub if a stub fits. If not even a stub fits, leave the exit as it is.

### 6.2 Weights

| Family | Kind | Weight | May repeat |
| --- | --- | --- | --- |
| Bridge | Bridge span | 30 | yes |
| Bridge | Plain crossing | 10 | no |
| Bridge | Fenced crossing | 10 | no |
| Bridge | Stair tower | 10 | no |
| Bridge | Blaze platform | 5 | no |
| Bridge | Well room | 5 | no |
| Corridor | Corridor span | 25 | yes |
| Corridor | Corridor crossing | 15 | no |
| Corridor | Right turn | 5 | no |
| Corridor | Left turn | 5 | no |
| Corridor | Corridor stairs | 10 | yes |
| Corridor | Balcony junction | 7 | no |
| Corridor | Wart garden | 5 | no |

Consequences, informative:

- With all bridge kinds available, 3 draws in 7 give a span, and 1 draw in 14 gives the well room.
- A failed fit does not end the try, so the order of the kinds in table 6.2 is part of the rule.
- An exit left with nothing, in step 1 or step 5, is the corridor of the public bug report that ends abruptly with no broken end.

## 7. Construction

Every piece is stamped into the world as it is, replacing whatever terrain occupies its cells, and nothing outside the pieces is cleared.

### 7.1 Materials

A fortress uses eight materials and no others: nether bricks, nether brick fence, nether brick stairs, soul sand, nether wart, chest, blaze spawner and lava.

- Nether bricks form all floors, walls, roofs, arches, steps of the bridge family and supports.
- Nether brick fence forms railings, window panes, the balcony rail, the rail of the blaze platform, and gate-like frames at some entrances.
- Nether brick stairs appear only in the corridor family: the corridor stairs and the wart garden.

### 7.2 Shape of the two families

- **Bridges.** A bridge is 5 cells wide: a walkway 3 cells wide between brick side walls 1 cell high. The deck is 2 cells thick. The 3 cells above the walkway are cleared, and the bridge is open above that.
- **Corridors.** A corridor is 5 cells wide outside and 3 inside. The floor is 2 cells thick, the inner space is 4 cells high, and a brick roof 1 cell thick lies above it. Its windows are 1 cell wide and 2 high, with fence as panes.

### 7.3 Meeting the terrain

- A piece replaces every cell of its own shape. This includes its walkable space, which is set to empty. A buried corridor is therefore clear inside and can be walked.
- A bridge that runs through rock becomes a tunnel with a brick floor and rock walls.
- Rock beyond a piece is untouched. A stub or an abrupt end may face solid rock.
- Terrain features generated later, such as glowstone and huge fungi, may intrude into walkways.

### 7.4 Supports

- Columns of nether bricks run downward from the underside of a piece. A bridge span has them only under its two ends, 3 cells deep at each end across the full width. A corridor span has them under every cell of its floor.
- A column passes through empty cells, liquids, glow lichen and seagrass. It stops at any other cell, and in any case one cell above the bottom of the world.
- Supports lie outside every box. They do not count for section 9.

### 7.5 Building in parts

The world is generated chunk by chunk. A piece that crosses chunk borders must come out identical whatever the order in which its chunks are generated. Every random detail of a piece, such as the ragged edge of a stub or the presence of a chest, is therefore fixed when the layout is grown, not when cells are built.

### 7.6 Blueprints

Cell-by-cell blueprints of the 14 kinds are not part of this document yet. Two totals from the public blueprint pages give a sense of scale: the well room holds 1,447 nether bricks, 91 fences and 1 lava cell, and the wart garden holds 20 soul sand, 20 nether wart and 32 stair cells.

## 8. Contents

A fortress holds four things of value: blaze spawners, loot chests, nether wart and one lava source. The figures were checked against the game's code and data files.

### 8.1 Blaze spawners

Each blaze platform carries one spawner set to produce blazes, at the centre of its fenced platform. A fortress has 0, 1 or 2 of them. How a spawner works is out of scope.

### 8.2 Chests

Chests occur only in corridor turns, in the inner corner. Each turn holds one with probability 1/3, decided independently. With at most 20 turns, a fortress has at most 20 chests.

The contents of a chest are drawn when it is first opened, from two pools.

**Pool A: 2 to 4 draws**, each independent, by weight out of 78.

| Item | Count per draw | Weight |
| --- | --- | --- |
| Gold ingot | 1 to 3 | 15 |
| Saddle | 1 | 10 |
| Golden horse armor | 1 | 8 |
| Nether wart | 3 to 7 | 5 |
| Iron ingot | 1 to 5 | 5 |
| Diamond | 1 to 3 | 5 |
| Flint and steel | 1 | 5 |
| Copper horse armor | 1 | 5 |
| Iron horse armor | 1 | 5 |
| Golden sword | 1 | 5 |
| Golden chestplate | 1 | 5 |
| Diamond horse armor | 1 | 3 |
| Obsidian | 2 to 4 | 2 |

**Pool B: 1 draw.**

| Item | Count | Chance |
| --- | --- | --- |
| Nothing | 0 | 14 in 15 |
| Rib armor trim smithing template | 1 | 1 in 15 |

Robert substitutes the items of his own game. The structure to keep is two pools, the draw counts and the relative weights.

### 8.3 Nether wart

Each wart garden holds 20 cells of soul sand, each planted with nether wart, at the base of its stairway. A fortress has 0, 1 or 2 gardens. The wart is planted at its youngest growth stage.

### 8.4 Lava

The well room holds exactly one lava source, in the well at its centre. No other piece contains lava.

## 9. Creatures

A fortress does not place creatures. It replaces the list from which the world's ordinary hostile spawning draws, at positions that pass one of two tests. The rule and the list come from public documentation.

### 9.1 Where the fortress list applies

When the world is about to spawn a hostile creature at a position, the fortress list replaces the biome's list if either test passes:

1. **Inside a piece.** The position lies inside the box of one single piece. The material underfoot does not matter.
2. **On brick inside the fortress.** The position lies inside the overall box, and the cell directly below it is nether bricks.

If neither test passes, the biome's own list applies. After the list is chosen, spawning proceeds by the ordinary rules of the creature drawn. Those rules are out of scope.

### 9.2 The fortress list

| Creature | Weight out of 28 | Group size |
| --- | --- | --- |
| Blaze | 10 | 2 to 3 |
| Wither skeleton | 8 | 5 |
| Zombified piglin | 5 | 4 |
| Magma cube | 3 | 4 |
| Skeleton | 2 | 5 |

The list is the same in every biome. The game's data file confirms the list, including a group size of 5 for the skeleton.

Consequences, informative:

- Blazes and wither skeletons spawn nowhere else in the world.
- Supports are outside every box, so test 1 never passes on a support.
- Test 2 reaches beyond the pieces. A brick floor laid by a player anywhere inside the overall box draws from the fortress list, which is why the boxes must be recorded with the world and not discarded after building.
- The biome around a fortress changes how busy it is, because the biome decides what competes for the shared creature limit. The fortress list itself does not change.

## 10. Acceptance tests

Robert's implementation matches when its fortresses have every property below. The target is fortresses that cannot be told apart from real ones by inspection or by statistics. Reproducing the exact fortress the real game builds for a given seed is not a target, since that depends on the game's own random number sequence.

The same checks, run on fortresses in the real game, settle the **(V)** rules. A survey means a tally over at least several hundred generated fortresses.

| Id | Check | Expected | Sections |
| --- | --- | --- | --- |
| F1 | Generate the same world twice. | The fortresses are identical cell for cell, whatever the order of exploration. | 4.1, 7.5 |
| F2 | Survey of sites by region. | At most one site per region. No start position within 64 cells of the south or east edge of its region. Sites spread evenly over the remaining square. | 3 |
| F3 | Survey of sites by type. | Outside basalt deltas, 2 sites in 5 are fortresses. In basalt deltas, all are. | 3 |
| F4 | Locate the start piece. | A plain crossing centred on local coordinates 11, 11 of a chunk. | 3, 4.1 |
| F5 | Measure the overall box. | It lies between heights 48 and 70 whenever it is no taller than that band. | 3 |
| F6 | Census of kinds per fortress. | No count exceeds its cap. Never more than one well room. | 5 |
| F7 | Trace the connections. | Every corridor family piece is reached from the start piece only by passing through the well room. A fortress without a well room has no corridor family pieces. | 4.4 |
| F8 | Compare all boxes pairwise. | No two boxes share a cell. | 4.2 |
| F9 | Measure extent and chains. | No piece attaches more than 112 cells from the lowest corner of the start piece's box along either axis, and no stub appears beyond that line. No chain is longer than 30, stubs aside. | 4.3 |
| F10 | Survey of the kinds attached directly to start pieces. | Shares close to 30 : 10 : 10 : 10 : 5 : 5 in the order of table 6.2. Two equal non-span kinds on one start piece are rarer than chance alone would give. | 6 |
| F11 | Survey of corridor turns. | About 1 turn in 3 holds a chest. No chest anywhere else. | 8.2 |
| F12 | Survey of chest contents. | Item shares follow pool A. The smithing template appears in about 1 chest in 15. | 8.2 |
| F13 | Inspect a fortress buried in rock. | Corridors and rooms are clear and walkable. Rock outside the pieces is untouched. | 7.3 |
| F14 | Inspect a fortress over the lava sea. | Supports run from the pieces down through the lava to solid ground. | 7.4 |
| F15 | Lay test floors and watch what spawns. | Any floor inside one piece's box: fortress creatures. Brick floor inside the overall box but outside every piece: fortress creatures. Other floor in that same place: biome creatures. Brick floor outside the overall box: biome creatures. | 9.1 |
| F16 | Count the lava sources and the spawners. | One lava source per well room and none elsewhere. One blaze spawner per blaze platform and none elsewhere. | 8.1, 8.4 |

## 11. Open points and sources

A second pass checked the first draft's twelve open points against the game's code and data. Nine are closed, two are closed in part, the blueprints are still missing, and one new point appeared.

| No. | Point | Where | Outcome |
| --- | --- | --- | --- |
| 1 | Cell-by-cell blueprints of all 14 kinds. | 5, 7.6 | Still missing. They can now be derived from the examined code. |
| 2 | The growth procedure. | 4 | Confirmed, with one addition: the balcony junction as a second crossover. |
| 3 | The weights, the repeat rule and the 5 tries. | 6 | Confirmed. |
| 4 | The limits: 112 cells, chain length 30, the height band, the floor at height 10. | 3, 4.2, 4.3 | Confirmed, with one correction: nothing is built beyond the distance limit. Still open: how the offset is drawn within the band. |
| 5 | Sizes of the pieces. | 5 | Confirmed. |
| 6 | Cap of the stair tower. | 5.1 | 3. The public page's 4 does not match the examined release. |
| 7 | What closes the entrance side of the start piece. | 5 | Nothing. That arm ends at the edge of the box. |
| 8 | What a corridor exit receives when it cannot grow. | 5.3, 6.1 | The same bridge-like stub as a bridge exit, or nothing. |
| 9 | What follows a failed fit within one try. | 6.1 | Settled: the try falls through to the kinds listed after the drawn one. |
| 10 | Group size of the skeleton. | 9.2 | 5. |
| 11 | Box of the plain crossing. | 5.1 | 19 by 10 by 19. |
| 12 | Growth stage of the wart, and which way chests face. | 8 | Wart: youngest stage. Chest facing: still open. |
| 13 | The second creature test, and the fortress that replaces a bastion in basalt deltas. | 9.1, 3 | New. Both are decided outside the examined files and rest on public documentation. |

### Sources

- [Nether Fortress](https://wiki.ronlab.site/content/minecraftwiki_en_all_maxi_2025-11/Nether_Fortress), Minecraft Wiki, November 2025 snapshot: regions, margin, odds, basalt deltas, start position, kinds and caps, burial, supports, boxes.
- [Nether Fortress](https://fandom.reallyaweso.me/minecraft/wiki/Nether_Fortress), a second copy of the wiki article: the two creature tests, the creature list, the chest pools.
- Blueprint pages [Lava Well Room](https://minecraft.wiki/w/Nether_Fortress%2FStructure%2FLava_Well_Room) and [Nether Wart Farm](https://minecraft.wiki/w/Nether_Fortress%2FStructure%2FNether_Wart_Farm): material totals as shown in search results only. The pages themselves could not be opened.
- Bug tracker entries [MC-216224](https://bugs.mojang.com/browse/MC-216224) and [MC-267300](https://bugs.mojang.com/browse/MC-267300): summaries only, on corridors that end abruptly and on a box that is one layer off.
- The game's compiled fortress classes and three data files, from a jar supplied by the user: growth, selection, sizes, limits, loot, creature list.
