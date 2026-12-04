# Cleanroom specification: water flow

Dec 2, 2026 · @Asger

## 1. Scope and provenance

This document describes how water spreads, settles and recedes in Minecraft: Java Edition, as a player can observe it, in terms that do not depend on any programming language or engine.

**Roles.** This is the output of Gary, the describer in a cleanroom split. Robert, the implementer, builds from this document alone. Robert must not consult the game's code, decompiled code, mods or third-party reimplementations.

**Version described.** Java Edition from release 1.13 onward, the release that first let water share a cell with certain objects. The rules were then checked against a release with readable class names, which means 26.1 or later. Sections 3 to 7 and 9 to 11 should also hold for older releases such as 1.7.10, but that is not verified. Section 8.3 does not exist in those releases. Bedrock Edition differs in several rules and is not described.

**In scope.** Per-cell state, timing, spreading, receding, source creation, obstacles, outcomes of contact with lava, current, nominal surface height.

**Out of scope.** Lava's own flow, buckets, rain, ice, sponges, bubble columns, cauldrons, swimming, sound, particles, light, colour, world generation, and behaviour at the edge of the loaded world.

**Inputs consulted.** First pass: the public wiki pages on Water and Fluid, and titles of public bug tracker entries. Second pass: the game's compiled code for water, lava and the liquid cell, taken from a jar supplied by the user and read as disassembly. No code is reproduced in this document, and no internal name from the code appears in it.

**Status of the rules.** After the second pass, every rule in sections 3 to 11 is confirmed against the code unless it still carries the tag **(V)**, meaning: verify in the running game. The remaining tags mark things decided outside the examined files. Section 13 lists them. Because Gary has now read the code, this document is the only thing that may cross to Robert.

**Wording.** "Must" marks behaviour required for a match. "Informative" marks context that Robert may ignore.

## 2. Terms

Every term below is used with exactly this meaning in the rest of the document.

| Term | Meaning |
| --- | --- |
| Cell | One unit cube of the world grid, addressed by three integers. |
| Tick | The world's fixed time step: 1/20 of a second. |
| Horizontal neighbours | The four cells that share a side face with a cell. |
| Above, below | The cell sharing the top face, and the cell sharing the bottom face. |
| Source | A water cell that sustains itself. The flow rules never change or remove it. |
| Flowing water | A water cell that exists only while a horizontal neighbour feeds it. |
| Falling water | A water cell that exists only while the cell above feeds it. |
| Amount | How full a water cell is, as an integer. Flowing water has 1 to 7. A source and falling water both count as 8. Public documentation uses "level", which is 8 minus the amount. |
| Blocked cell | A cell whose contents refuse water. See 8.1. |
| Washable cell | A cell holding an object that water destroys on entry. See 8.2. |
| Container cell | A cell holding an object that can share the cell with a source. The game calls this "waterlogging". See 8.3. |
| Open cell | A cell that can receive water: an empty cell or a washable cell. |
| Connected | Two cells sharing a face are connected unless solid parts cover that whole face. See 8.4. |
| Stands over a drop | A cell stands over a drop when the cell below it holds water, or is open and connected to it. |
| Re-evaluation | The event in which one water cell applies sections 5 and 6. |
| Current | The direction in which a water cell pushes things. Derived, never stored. See section 10. |

## 3. State

Each cell holds exactly one of four water states, and nothing else about water is stored.

| Water state | Amount | Lasts without supply |
| --- | --- | --- |
| None | 0 | not applicable |
| Source | counts as 8 | yes |
| Flowing | 1 to 7 | no |
| Falling | counts as 8 | no |

- There is no stored direction, velocity, volume or pressure.
- Water is not conserved. One source feeds any number of flowing cells forever, and flowing cells vanish without going anywhere.
- Flowing and falling water occupy only cells that hold no object. A source may also occupy a container cell (8.3).
- The whole behaviour is a local rule: a cell decides from itself, its four horizontal neighbours, the cell above and the cell below. The one exception is the search in 6.3, which looks up to 5 steps away.

## 4. Timing

Water changes only through re-evaluations, and every re-evaluation happens 5 ticks after the event that caused it.

A re-evaluation of a water cell must be scheduled 5 ticks ahead when any of these happens:

1. Water newly appears in the cell.
2. The contents of any of its six face-sharing cells change. This covers water appearing, changing amount or vanishing, and an object being placed or removed.
3. The cell changed its own state during a re-evaluation and still holds water.

Further rules:

- A cell has at most one pending re-evaluation. Scheduling a second one while the first is pending has no effect. **(V)**
- Re-evaluations due on the same tick run one at a time, in the order they were scheduled. Each one sees the results of those before it. **(V)**
- Sources are re-evaluated too. They skip section 5 and perform section 6.

Consequences, informative:

- A spreading front advances 1 cell per 5 ticks, which is 4 cells per second, both sideways and downward.
- Water at rest has no pending re-evaluations and causes no work.

## 5. Re-evaluation, part one: the cell's own state

A flowing or falling cell C recomputes its own state from its surroundings, using the first rule below that matches. A source skips this section.

1. **Become a source.** Count the horizontal neighbours of C that are sources and connected to C. If the count is 2 or more, and the cell below C is either a solid blocked cell or a source, C becomes a source. Section 7 gives the details.
2. **Become falling water.** Otherwise, if the cell above C holds water of any state and is connected to C, C becomes falling water. The source rule is tested first.
3. **Become flowing water.** Otherwise, let m be the largest amount among the horizontal neighbours that hold water and are connected to C. A source and falling water count as 8. If m is 2 or more, C becomes flowing water with amount m minus 1.
4. **Vanish.** Otherwise C becomes empty.

After the rule is applied:

- If the state of C changed, the six face-sharing cells are notified as in section 4, and C is scheduled again if it still holds water.
- If C became empty, the re-evaluation ends here.
- Otherwise C continues with section 6, using its new state. It does so even when its state did not change.

Consequences, informative:

- **Receding.** When a supply is cut, each fed cell steps down toward 1 less than its strongest remaining neighbour, repeatedly, until it vanishes. No separate "drying" rule exists.
- **Meeting streams.** Where two flows meet, each cell takes the stronger supply. Amounts never add up.
- **No uphill flow.** Flowing water never rises, and a falling cell is fed only from directly above.

## 6. Re-evaluation, part two: spreading

A water cell C first tries to send water down, and sends water sideways only when it cannot go down. Sideways flow goes only toward the nearest drop when one lies within 5 steps.

In every case, the state that a receiving cell gets is computed by applying section 5 to that receiving cell. Usually this gives falling water below C, and flowing water one amount weaker than C beside it. It gives a source when rule 1 of section 5 holds for the receiving cell.

### 6.1 Downward

Let B be the cell below C. If B is open, holds no water and is connected to C, water must be placed in B.

If water was placed in B, C sends nothing sideways in this re-evaluation, with one exception: if C has 3 or more horizontal neighbours that are sources, C also performs 6.2 to 6.4. This count ignores connection.

If B holds lava, see section 9.

### 6.2 Whether to spread sideways

If nothing was placed in B, C spreads sideways when either of these holds:

- C is a source.
- C does not stand over a drop. In plain words: C rests on something that is neither water nor able to take water.

So flowing or falling water that sits on top of other water sends nothing sideways. A source sitting on top of water does.

The outgoing strength p is 7 for a source, 7 for falling water, and the amount minus 1 for flowing water. If p is 0, nothing is sent. Flowing water of amount 1 is therefore the end of a flow.

### 6.3 Which sideways directions

A horizontal neighbour N of C is a candidate when N is connected to C, is not a blocked cell and is not a source. N may already hold flowing or falling water.

Each candidate gets a score:

- 0 if N stands over a drop.
- Otherwise the smallest number of horizontal steps, from 1 to 4, that leads from N to a cell that stands over a drop. Each step moves to a horizontal neighbour that is connected, not blocked and not a source. A step may not directly reverse the previous step, and the first step may not return to C.
- 1000 if no such cell is found within 4 steps.

Only the candidates with the lowest score are kept. When no drop is in range, all candidates tie at 1000 and all are kept.

### 6.4 Placement

For each kept candidate N that holds no water, water must be placed in N, in the state section 5 gives for N. Kept candidates that already hold water are left alone. They adjust through their own re-evaluation.

Placing water in a washable cell destroys the object first (8.2). Existing water is never overwritten by spreading water.

Consequences, informative:

- **Reach.** On a flat floor a source feeds amounts 7, 6, 5, 4, 3, 2, 1, so the flow ends 7 cells from the source. Downward reach is unlimited.
- **Drop seeking.** A drop within 5 steps of C pulls all of C's sideways flow toward it. The count is the first step into N plus at most 4 more.
- **Waterfalls restart.** Falling water that lands on a floor spreads with strength 7, as a source would.

## 7. Source creation

A cell becomes a new source when two sources flank it and it has firm footing. This is the only way the flow rules create a source.

All three conditions must hold:

1. At least 2 of the cell's horizontal neighbours are sources and connected to it. They need not be opposite each other.
2. The cell below is a solid blocked cell, or is itself a source.
3. The world setting for water source creation is on. It is on by default.

The rule applies in two places:

- To a flowing or falling cell during its own re-evaluation (rule 1 of section 5).
- To a cell without water at the moment a neighbour places water in it (section 6). Such a cell becomes a source directly, with no flowing stage in between.

Further rules:

- The flow rules never remove a source. Only outside action does: a player or mechanism taking it, an object placed into the cell, or a lava reaction.
- A source inside a container cell counts as a flanking source only through faces where it is connected (8.4).

Examples, informative: two sources in opposite corners of a 2 by 2 basin one cell deep turn the other two cells into sources. Two sources at the ends of a 1 by 3 trench turn the middle cell into a source. Taking one source out of either arrangement refills it 5 ticks later.

Bedrock Edition uses different conditions and timing here. They are not described.

## 8. Obstacles

Every kind of object needs one property for water: it blocks water, is washed away by water, or can contain water. Robert assigns this property to each object in his own world; the object lists below are informative.

### 8.1 Blocked cells

A blocked cell never receives water, and the search in 6.3 does not pass through it.

- Every object that stops a walking creature is blocked. Glass is an example.
- The game decides openness by list, not by shape. A cell is open only if it is empty, or its object is on a list of objects that fluids wash away. Doors, signs, ladders and sugar cane are not on that list, so they block water although a creature can walk through them. The list itself was not among the examined files.
- An empty container object is blocked for flowing and falling water (8.3).

"Solid blocked cell" in sections 5 and 7 means a cell filled by an ordinary full solid object such as stone. **(V)** for which partial objects count as solid footing.

### 8.2 Washable cells

A washable cell is open. When water is placed in it, the object is destroyed, its item form is dropped in the cell, and the cell then holds the water.

Examples: plants other than trees, snow layers, torches, carpets, redstone dust, cobwebs and flower pots. The dropped item is afterwards carried by the current (section 10).

### 8.3 Container cells

A container object can share its cell with a source, and with no other water state. Slabs, stairs, fences and trapdoors are examples.

- An empty container is filled, meaning it gains a source, when the conditions of section 7 hold for its cell. Flowing or falling water alone never enters it.
- A filled container behaves as a source in sections 5 to 7, limited by connection (8.4).
- Removing the object from a filled container leaves an ordinary source. Placing a container object into a source keeps the source.
- An object that fills its whole cell, such as leaves, lets no water out at all.

This subsection is separable. An implementation without container objects drops 8.3 and loses nothing else.

### 8.4 Connection

Two cells that share a face are connected unless the solid parts of the two cells, taken together, cover that entire face.

- Two cells without objects are always connected.
- A filled stair releases no water through its full faces, and does release water through its stepped faces.
- The same test applies vertically, between a cell and the cell below or above it.

## 9. Contact with lava

Water and lava never share or exchange cells. Contact turns the lava cell, or the water cell lava falls into, into stone-like solid matter. Only the outcomes are specified here; how lava itself flows is out of scope.

| Arrangement | Outcome |
| --- | --- |
| Water of any state touches a lava source from above or from the side | The lava source becomes obsidian. |
| Flowing lava has water of any state beside it or above it | The flowing lava cell becomes cobblestone. |
| Lava flows downward into a cell holding water | That cell becomes stone. |

- In the first two rows no water is consumed. In the third row the water cell is replaced.
- The new solid cell changes the surroundings, so the neighbouring water cells are notified as in section 4.
- Water may take over a lava cell only if that cell is at least 4/9 full: flowing lava of amount 4 or more, a lava source, or lava with lava above it. Thinner lava refuses water. In practice the reactions in the table usually happen first.

## 10. Current

The current of a water cell points from fuller water toward emptier water, and is computed on demand from the amounts around the cell. The arithmetic below is confirmed against the game's code.

Give every water cell a nominal height h equal to its amount divided by 9. A source and falling water have h = 8/9.

For a water cell C, each horizontal neighbour N in direction d contributes a length along d:

- N holds water: h(C) minus h(N). A fuller neighbour gives a negative length, which points back toward C's other side.
- N holds no water, the object in N is not on the game's list of objects that block fluid flow, and the cell below N holds water of height k: h(C) minus (k minus 8/9). That water counts as lying one full step lower.
- Any other case: nothing.

The four contributions are added as vectors. A non-zero result is scaled to length 1. The current carries direction only, not strength.

Falling water gets one addition. If any horizontal neighbour of C, or the cell above that neighbour, has a solid side face, then 6 units downward are added to the unit horizontal vector and the result is scaled to length 1 again. A cell that holds water never counts as solid here, and neither does ice. A waterfall running down a wall thus pushes almost straight down.

Use of the current, informative: things floating in water are pushed along it every tick, and the surface texture is drawn streaming along it. Public documentation gives the resulting speed for players and creatures as about 1.39 metres per second. The push itself belongs to the movement rules and is out of scope.

## 11. Surface shape

A water cell is drawn as a partly filled cube whose fill height follows its amount. This is presentation only and has no effect on sections 4 to 9.

- Nominal fill height is the amount divided by 9 of a cell. A source therefore sits visibly below the top of its cell, at 8/9.
- A water cell with water in the cell above it is drawn full, to the top of the cell.
- Falling water is drawn full height.
- The top surface is not flat per cell. Its four corners are blended with the neighbouring cells, so the surface slopes from fuller toward emptier water. Any blending that keeps the surface continuous across cell edges is acceptable.

Public documentation tabulates visible height ranges per distance from the source in eighths of a cell. The ninths above are what the game's code uses, both for the fill level and for the current.

## 12. Acceptance tests

Robert's implementation matches when every scenario below gives the expected result. Each scenario can also be run in the real game, which settles the **(V)** rules it exercises. Tick 0 is the moment the described water is placed. "Floor" means a flat layer of ordinary solid cells with empty cells above it.

| Id | Setup | Expected | Sections |
| --- | --- | --- | --- |
| T1 | One source on a large floor. | Flowing water appears in the ring at step distance d at tick 5 times d. It ends at d = 7. The amount at distance d is 8 minus d. The result is a diamond of 113 water cells, 15 across. | 4, 5, 6 |
| T2 | T1 settled, then the source is removed. | Amounts only ever decrease. All water vanishes. No isolated cell remains. | 5 |
| T3 | A channel 1 cell wide with walls and a floor, a source at its closed end. | Seven flowing cells with amounts 7 down to 1. The eighth cell stays dry. | 6 |
| T4 | One source on a floor. The floor cell 3 steps east of the source is missing. | Water appears only to the east: amounts 7, 6, then 5 over the gap, then falling water below. No water north, south or west. | 6.3 |
| T5 | As T4, but the missing floor cell is 6 steps east. | At tick 5 water appears on all four sides of the source, because the gap lies outside the search range. | 6.3 |
| T6 | One source with empty cells on all sides and below, far above a floor. | Tick 5: falling water below it and nothing beside it. Tick 10: flowing water on its four sides. | 6.1, 6.2 |
| T7 | A channel on top of a cliff, a source at its closed end 3 cells from the edge. | Water runs to the edge, one flowing cell hangs past the edge, and a column of falling water runs to the ground. Every column cell is full height. At the base, water spreads 7 cells with amounts 7 down to 1. | 5, 6 |
| T8 | A basin 2 by 2 and 1 deep. Sources in two opposite corners. | The other two cells are sources by tick 10 at the latest. Removing any one source: it is back 5 ticks later. | 7 |
| T9 | A trench 1 by 3 and 1 deep. Sources at both ends. | The middle cell becomes a source. | 7 |
| T10 | T8 with source creation switched off. | The other two cells hold flowing water of amount 7 and never become sources. | 7 |
| T11 | Two sources with one cell between them, the middle cell standing over empty cells. | The middle cell holds flowing water and does not become a source. Water falls from it. | 7 |
| T12 | A torch on a floor, next to a newly placed source. | At tick 5 the torch is gone, a torch item lies in the water, and the cell holds flowing water of amount 7. | 8.2 |
| T13 | T3 with a sign standing in the fourth cell after the source. | The three cells before the sign hold amounts 7, 6, 5. The sign cell and everything beyond stay dry. | 8.1 |
| T14 | T9 with a slab in the middle cell. | The slab becomes filled. Removing the slab leaves a source. | 8.3 |
| T15 | T3 with an empty slab in the fourth cell after the source. | The slab stays empty and the channel beyond it stays dry. | 8.3 |
| T16 | Flowing water reaches the side of a lava source. | The lava source becomes obsidian. The water remains. | 9 |
| T17 | Flowing lava reaches the side of flowing water. | The flowing lava cell becomes cobblestone. | 9 |
| T18 | Lava falls onto a source from above. | The cell that held the source becomes stone. | 9 |
| T19 | T3 settled. An item is dropped into the cell beside the source. | The item drifts away from the source and comes to rest at the dry end of the flow. | 10 |

## 13. Open points and sources

A second pass checked the first draft's eight open points against the game's code. Six are closed, two remain in part, and one new point appeared.

| No. | Point | Where | Outcome |
| --- | --- | --- | --- |
| 1 | Receding arithmetic: strongest remaining neighbour minus 1. | 5, rule 3 | Confirmed. |
| 2 | Order of the source rule and the falling rule. | 5, rules 1 and 2 | Confirmed: the source rule is tested first. |
| 3 | One pending re-evaluation per cell, and scheduling order on the same tick. | 4 | Still open. The world's scheduler decides this, and it was not among the examined files. Only end states are required to match. |
| 4 | Sideways spread while also flowing down, with 3 or more flanking sources. | 6.1 | Confirmed. The count ignores connection. |
| 5 | Details of the drop search. | 6.3 | Confirmed: at most 4 steps beyond the first, no direct reversal, through flowing water but not through sources or empty containers. |
| 6 | Current arithmetic and the downward addition for falling water. | 10 | Confirmed, with one correction: the test on an empty neighbour uses a list of objects, not walkability. |
| 7 | Fill heights. | 11 | Confirmed: ninths. |
| 8 | Water entering lava, and solid footing. | 9, 8.1 | Lava settled, see section 9. Which objects count as solid footing is still open: it is a property of each object, set outside the examined files. |
| 9 | Contents of two object lists: objects that fluids wash away, and objects that block fluid flow. | 8.1, 8.2, 10 | New and open. The lists are data files in the game's jar, under its block tags, and were not among the examined files. |

Also unverified: that sections 3 to 7 and 9 to 11 hold unchanged in release 1.7.10. The time a flow takes to recede fully is left unspecified on purpose.

### Sources

The two wiki pages were read in a November 2025 snapshot of the Minecraft Wiki. The compiled classes for water, lava and the liquid cell came from a jar supplied by the user.

- [Water](https://wiki.ronlab.site/content/minecraftwiki_en_all_maxi_2025-11/Water): spreading, reach, speed, drop preference, source creation, washable objects, lava outcomes, push speed.
- [Fluid](https://wiki.ronlab.site/content/minecraftwiki_en_all_maxi_2025-11/Fluid): levels, falling water, search range, source creation in Java Edition, container objects, lava outcomes, differences in Bedrock Edition.
- Bug tracker entries [MC-219909](https://bugs-legacy.mojang.com/browse/MC-219909) and [MC-248683](https://bugs.mojang.com/browse/MC-248683): titles only, as confirmation of the search range limit and of asymmetric receding.
