# The Tally: five gates before the challenge rooms

Final design, 28 December 2026, after a critic (section 14). It is what the
builders work from. Nothing here is built, compiled or seen in the game, and
no sound was listened to. All pictures come from own programs. All figures
are our own, so all of them are APPROX. Places are below the folder of this
design; the code that was read is W/dr.

- `art/gate_1.txt` to `gate_5.txt`: the exact art, as letters and inks.
- `art/moves.json`: every movement, one value a tick.
- `out/show_1` to `show_6`: the pictures for the owner.
- `out/*.png`: all other pictures (section 13). `tools/`: what made them.

Who reads what: everybody 1 to 3; unit 1 also 8 and 9; unit 2 also 4, 5 and
9; unit 3 also 4, 6 and 7; unit 4 also 2 and 7. Units and signatures are in
section 11, the constants in section 9.

## 1. The idea, for the owner

The Wardens kept count. Below the keep they went down five times, and each
time they made a mark on the door behind which it was worst.

On the first door somebody did it with a piece of chalk. The door is seven
boards that had never met before, one of them new, one hinge of iron and one
cut out of a boot. The horseshoe over it hangs the wrong way up, so the luck
runs out. It sticks. Then it does not stick at all, and a chain catches it.
Nobody remembers the dog.

On the second somebody had learned the trade. On the third they had lost
people, and the marks are the swords of the champions; the middle one is the
bolt. The fourth was made when the water would not go. Its guard has been
awake for a very long time and looks it. And the fifth stroke of a count is
not drawn beside the others: it goes through them. So does this one, and the
gate opens along the cut.

**A mark is one stroke of a tally.** The owner's own word is the design: "Let
the first one show one mark, the second two and so forth". One, two, three,
four, and then the picture that everybody knows for five.

**The gates sing one tune.** As one comes near, the strokes take light one
after the other, each with its note. Every gate gets one note further than
the one before it. Only the fifth sings the tune to its end.

**An eye wakes over them.** Over door 1 there is a horseshoe. Over 2 an iron
eye that sleeps. Over 3 a helm with something in it. Over 4 an eye that is
open and tired. Over 5 the eye of the last portal, between two dragons, shut
until one stands before it, and then it looks at him. Round its strokes lie
twelve small eyes ("Bring 12 eyes", the last sign of the lore says; here one
sees them first).

**They come to life, one more than the other.** Nothing moves on 1. In 2 the
lamps flicker. In 3 the helm blinks, now and then. In 4 water rises behind
the glass. In 5 the fire burns, and the eye follows him.

Two other ideas were drawn and dropped (`out/ideas.png`): n eyes, which from
12 blocks away are a pattern of dots, and n fires, which the halls have
already as braziers. Upright strokes are counted at a glance.

## 2. Where one stands (from the plan, `builder_level.rs`)

f is the floor of the staging hall; u is east, v is south. All openings are 3
wide, 4 high, one block thick.

| Gate | Opening (u; v), floor | One comes from |
| --- | --- | --- |
| arena 1 in | -19..-17; 11, f-3 | the hall door at u -11, 12 blocks |
| arena 1 out | -19..-17; -11, f-3 | inside |
| arena 2 in | -11; -20..-18, f-6 | the way out of arena 1, aslant |
| arena 2 out | 11; -20..-18, f-6 | inside |
| arena 3 in | 18..20; -11, f-9 | the way out of arena 2, aslant |
| arena 3 out | 18..20; 11, f-9 | inside, to the reward room |

- **Light.** Safe rooms have block light 8 or more on every cell (R531). In
  an arena the wall with the gate has about 6 to 8 until it is won (worked
  out by hand). The pictures use the game's own curve (`light_map.rs`).
- **Size.** The owner plays with a field of view of 109.6 degrees. On 1080
  lines a block is then 32 pixels high at 12 blocks, so one texel of a gate
  is one pixel. That is why a stroke is 8 texels wide and 52 to 58 high, 18
  from middle to middle, and why nothing fine carries the count.
- **Today.** The openings are air. When a fight starts, 24 Warded Grates
  stand there in the same tick (`StrongholdCells::set_gates`); when it ends
  they are air again. A pass writes air (or grate) into all gate cells once
  a second and whenever a chunk comes (`StrongholdCells::reconcile`).

### Two things have to go

**The corbels over the gates.** `wall_relief` hangs a corbel, one block deep,
from row 4 up over 10 of the 12 gate faces of a level (`tools/corbels.py` is
a port of the rule and lists them). They would stand in every crown. The
crown takes the place of the corbel.

**Three columns of piers.** A pier of the steps stands right beside the
opening before arena 2 (u -12, v -17), before arena 3 (u 17, v -12) and in
the reward room (u 17, v 12). As the land stands, one coming down the steps
counts too few, and the owner asked for one mark on the first and two on the
second. Of these three columns only the foot stays (`detail_warded` in
`stepped_row`): one block over the floor before the arenas, level with it in
the reward room. No step, floor or way changes. Strokes seen, by rays through
the cells of the plan (`tools/rays.py`), for one in the way out of the arena
before:

| Before arena | Gate | As it stands: heads seen | Column cut |
| --- | --- | --- | --- |
| 2 | 1, 2, 3, 4, 5 | 0 of 1, 1 of 2, 1 of 3, 2 of 4, 2 of 4 | all |
| 3 | 1, 2, 3, 4, 5 | 1 of 1, 1 of 2, 2 of 3, 2 of 4, 2 of 4 | all |

With the columns cut the head and the middle of every stroke are seen from
the way out of the arena before; the edge of the upper floor hides the foot
of most until he has gone two blocks on. Before arena 2 gates 2 to 5 lack at
least one the whole way down as the land stands. `out/third.png` shows arena
3 both ways.

## 3. The five gates

Common to all: the band of the marks is rows 38 to 90 of 128 (its middle 2.0
blocks over the floor). Strokes stand at x 48; 39, 57; 30, 48, 66; 21, 39,
57, 75; and for gate 5 the same four and the cut along x + y = 112.

| | 1 The Boards | 2 The Bound Gate | 3 The Champions' Gate | 4 The Tide Gate | 5 The Last Stroke |
| --- | --- | --- | --- | --- | --- |
| Theme, lore | Night: "the dark crept up" | Depths: "we learned how they hunt" | Raid: "our champions stood in each gap" | Deep: "we set a guard in it, old and cold" | Fire: "last, the fire... Bring 12 eyes" |
| Stuff | boards, rust, chain, a boot | oak, wrought iron, slates | bronze gone green, iron, stone | sea stone, silver, pearl, coral | black stone, gold, ruby |
| Outline | a crooked beam | a gable | battlements and a helm with a crest | two breaking waves and a thorned eye | two dragons, seven rays, an eye |
| A mark is | a chalk stroke | a slot with panes of horn, a lamp behind | a sword, point down | a window with the sea behind it | a pillar of fire; the fifth is the cut |
| Marks, awake | ece5d3, hardly a halo | ffe6a6 amber | f6fff2 on 62dc8e green | f0ffff on 2cb6e8 blue | gold up to ffe890; the cut alone is white |
| Also lights | nothing | nothing | eyes of the helm, pommels | the eye, pearls, and the silver round the windows, half as bright | 12 eyes, stars, fire, gold lines, dragons |
| It opens by | sticking, then flying open into a chain | two leaves that swing, heavy and even | the middle sword drawn up, wheels, leaves into the wall | four panels that sink, the middle ones first | light in the cut, then two halves that glide away from it |
| It is barred by | a plank on one nail that turns across | an iron drawbar out of the wall | the middle sword | the flood itself; the guard glares | the cut that closes |
| Moves by itself | nothing | the lamps | the helm blinks | water and bubbles | fire, and the eye follows him |

Small things that are drawn and should survive the building:

- 1: a hole where a knot fell out (one can peep through it into the arena), a
  gnawed corner, a board over a place where a fist came through, a bent nail,
  a pale smear on the grey board where somebody counted wrong and wiped it
  away with a sleeve, a hook on each side that holds nothing.
- 2: the iron eye sleeps, one lid, five lashes. No board of the two leaves is
  the same; one lower strap is a repair by another smith; one slate is new.
- 3: one looks through the lattice at the top. The small wheel has 8 teeth
  and the great one 16, equally far apart, so they really drive each other.
- 4: the lid of the guard hangs a little.
- 5: cold black with stars above, warm black with fire below; the feet of the
  columns are claws round a ruby. No two tongues of the fire are alike. Black
  lies only where the fifth stroke crosses the four.

In a wave every mark is red, whatever its own colour is. Red means the same
thing five times. The form of the marks stays, so nobody has to tell colours
apart: shut and barred is also seen by the plank, the bar, the glare.

At rest and light 9 a stroke gives 14 to 50 times the light of what lies
beside it (`tools/contrast.py`, linear light). On the right half the light
comes from the left as well: the halves are drawn by hand and not mirrored.

## 4. The art files

The file is the art: `gate_n.txt` goes to `crates/render/art/tally/` as it
is. Its head explains the form. In short:

- `INKS n`, then a line for each letter: letter, dull colour, then the colour
  with which it shines at rest, awake and in a wave, or `-` where it does not
  shine and shows its dull colour in the light of the place; then its name.
- `PART name x y wide high front back group`, then `arena` when only the
  side of the arena has it, then `flat` when it has no edges; then its rows.
  `.` is a hole. x and y are texels of the opening (32 to a block, 96 by
  128, y down), as seen by one who is about to go into the arena. z is 0 in
  the middle of the wall and grows towards him; the wall is from -16 to 16.
- `frame`, `lids` and `pupil` stand once in the file and twice on the gate:
  the second time with front and back turned round (z times -1).
- A name with a number is another picture of the part without one.
  `stroke1` to `stroke3` (gate 4) and `fire1` to `fire3` (gate 5) follow each
  other every 4 ticks, round and round, while the gate is awake or red; at
  rest the first one stands still. `lids` is shut, `lids1` to `lids3` lie on
  the way to open, `lids2` is the glare of a wave, and open has no lids.
- Parts are listed from the back to the front.

Checksums (SHA-256, first 16 digits). `tools/export.py` writes the files only
when it is started itself, and reads them back texel for texel.

| File | Digits | Bytes |
| --- | --- | --- |
| gate_1.txt | 31cc2438c6da78b5 | 45180 |
| gate_2.txt | 20e6e1f56c2945f3 | 41037 |
| gate_3.txt | 3528d4f55bef66f3 | 42086 |
| gate_4.txt | 986013b04cae5af1 | 46396 |
| gate_5.txt | 1fd3354b96a8a60d | 88253 |
| moves.json | 7235308828b8aa7c | 3056 |

### Thickness

A gate is not a flat picture. A part that is not `flat` is made solid the way
the game makes a held item solid from its picture (`ItemModel::from_texels`):
two faces, and an edge wherever texels end. `out/aslant.png` shows what that
gives. The frame stands on both faces of the wall, from 13 to 20, 21 or 22.
What moves lies between -7.8 and 5.5.

### What is no part, and is drawn by numbers

- **The chain of gate 1.** From (36, 2, 20.5) on the beam to (12, 17, 3) on
  the door, which goes with it. 9 links, each a ring of 3 by 5 texels with a
  hole, turned by 90 degrees to the last one, colours 968e84 and 5c5046. Its
  length is the distance of the two ends at 100 degrees and 0.2 more. What is
  too long hangs in a bow: with d the distance now and L the length, the sag
  is the root of 0.375 d (L - d), as 4 sag t (1 - t) along it.
- **The bubbles of gate 4**, 3 in each window, squares of 1.4 or 2 texels at
  z 4.35, colour f4ffff, in a wave ffaa78. For window k from 0 and bubble i
  at the tick T: speed 0.22 + 0.05 ((3k + 2i) mod 4); y = 89 - (T speed +
  17i + 9k) mod 48; x = the middle of the window + 1.7 sin(0.33y + 2k +
  1.7i).
- **The cut of gate 5 while it is open.** The halves end in steps. Skip the
  edges of `slab` along the cut. On each half lies one plane from z -5 to 5
  through the outer corners of its steps: from (0, 112) to (96, 16) for the
  upper half, half a texel less in x and y for the lower one. Before it, on
  front and back at z 5 and -5, a strip 1.5 texels wide in x and y towards
  the half. So three quads for each half, and no dark step is ever seen.
  Strip and rim fffce8, middle of the plane ffce60; in a wave ff965a, e83c1a.
- **The sheet of light in it**, at z 0 along the whole cut, as wide as the
  gap times `sheet_of_light_5`; ffffff in its middle to ffd678 at its rims.
- **The pupil** goes towards the eye of the player: 2 texels aside when he
  stands 24 texels or more beside the middle, less in proportion; 1 texel
  down when he is nearer than 6 blocks.
- **The lamps of 2**: brightness 0.92 + 0.05 sin(0.37T) + 0.03 sin(1.13T +
  1).
- **The helm of 3** blinks: its two eyes show the dull colour for 3 ticks,
  every 90 to 160 ticks, by a hash of the gate and the count of the blinks.

### Looks, tile layers over the first

| Look | When | What shows |
| --- | --- | --- |
| dull | the ground of all | the first colour of each ink, in the light of the place |
| rest | nobody in the room before it | the marks with their second colour at full light |
| calm | awake | the third colour at full light |
| wave | a fight runs | the fourth colour at full light, breathing as the ship's gate does |

Halos go into `GlowBatch` (added light, hidden by blocks, hides nothing): a
skirt of 13 texels round each stroke, none on the stroke itself, in the
colour and strength of section 9; round the cut 17 texels and half as strong
again; on the floor 0.8 of that over 2.25 blocks. No block gives light, so
no light is worked out anew when a gate moves.

## 5. Movement, tick by tick

One value a tick, straight lines between them, already eased. The first value
is that of the tick in which it begins. Films: `out/film1.png` to `film5.png`
(opening from outside; the slam from inside; a win).

**Opening** (`open`):

```text
1 door    0 7 4 8 5 7 10 26 50 75 93 100 95 91 93 92
1 sag     0 0 0 0 0 0 0 0 0.3 0.6 0.9 1.6 1.1 1.5 1.4 1.4
2 leaf    0 1 4 10 19 30 42 54 65 74 81 86 89 90
3 bolt    0 2 10 28 54 78 96 96 96 96 96 96 96 96 96 96
3 leaf    0 0 0 0 0 1 4 9 16 23 30 36 41 45 47 48
4 mid     0 2 8 20 36 54 72 90 106 118 126 128 128 128 128 128 128
4 side    0 0 0 0 0 2 8 20 36 54 72 90 106 118 126 128 128
5 cut     0 1.5 2.5 3 3 4 8 15 24 34 45 56 66 74 80 83 84
```

**The slam** (`shut`):

```text
1 door    92 84 64 36 6 0 5 0 2 0
1 sag     1.4 1.2 0.9 0.5 0 0 0 0 0 0
2 leaf    90 80 62 40 18 4 0
3 bolt    96 96 96 96 96 80 40 0 3 0
3 leaf    48 44 35 22 9 1 0 0 0 0
4 side    128 116 88 54 22 4 0 0 0
4 mid     128 128 118 92 58 26 6 0 0
5 cut     84 74 56 34 15 4 0 0
```

**The bar** (`bar`), from the last tick of the slam on:

```text
1 bar     90 87 76 54 22 0 7 0
2 bar     104 82 50 18 0 0
```

**The bar after a win** (`win_lift`):

```text
1 bar     0 9 28 52 74 87 90
2 bar     0 10 38 76 104
```

**The sheet of light** (`sheet_of_light_5`), as a part of the gap:

```text
5 sheet   1 1 1 1 1 1 0.72 0.3 0.08 0
```

| Gate | Free at | Leaves meet | Bar across | After a win it begins, is free |
| --- | --- | --- | --- | --- |
| 1 | 8 | 5 | 14 | 3, 11 |
| 2 | 7 | 6 | 10 | 4, 11 |
| 3 | 10 | 5 | 7 | 2, 12 |
| 4 | 10 | 7 | with them | 2, 12 |
| 5 | 12 | 6 | with them | 2, 14 |

- `door` and `leaf` of 1 and 2 are degrees. **They swing out of the arena,
  always**, into the corner room or the reward room, from whichever side he
  comes. They turn about their corner on the side of the arena: x 1, z -2.5
  for the door, x 0 and 96, z -3 for the leaves. So an open leaf stands
  inside its own post and not in the way. `sag` leans the door in its plane
  about (1, 27), in degrees.
- `bar` of 1 is the plank, in degrees from level about its nail in the door
  at (66, 97.4). It goes with the door. Level, its ends lie behind the two
  laths `stops` in the jambs, so it holds a door that opens the other way.
  The door bangs against the same laths. The nail is not in the middle, so
  it falls.
- `bar` of 2 is how far the drawbar is out of the irons, to the right.
- 3: `bolt` up; both leaves by `leaf` to their sides. The great wheel, middle
  (19.5, 112.5), turns by leaf / 11 radians, the small one, middle (35.5,
  109.5), twice as far the other way. On the right leaf all mirrored.
- 4: `mid` and `side` go down into the floor.
- 5: `cut` is how far each half goes along the normal of the cut, up left and
  down right.
- A soft closing is the table of the opening backwards, at half its pace. The
  cells turn solid when it comes below `free`, and never on a body.
- What is more than 2 texels inside stone or floor need not be drawn.

**The way of the leaves.** A leaf that swings towards him must not touch
him. `tools/calls.py` walks six ways to the gates at a walk (0.216 blocks a
tick), a sprint (0.281) and sprint jumps (0.356). With a call at 6 blocks
the leaf of 1 stays 34 texels away or more. Those of 2 stay 3 or more away,
and 0 for one whose shoulder scrapes along the edge of the opening, where
they rest. If somebody stands in the arc when a gate begins to move, which
only a load, a pearl or a command can do, the leaf is at its end at once.

**The count** (`out/show_6_count.png`). It begins when his body is in the
opening that leads into the room before the gate: the hall door, or the gate
out of the arena before. Stroke k, from 0, begins at k times `count_step` and
fills from the floor up in one tick less; the cut of 5 runs from its foot to
its head. Then the rest wakes in 8 ticks: a rectangle grows from the band of
the marks by 12 texels a tick on all sides, and the lids open in four steps
of 2 ticks. If he calls the gate before the count is done, the strokes that
are still dark light one a tick, each with its note, as a quick run, and only
then the gate parts. No jump to the end.

Strokes lit when the gate is called, and ticks left between the free way and
his body in the opening:

| Pace | Lit when called | Gate 1 | 2 | 3 | 4 | 5 |
| --- | --- | --- | --- | --- | --- | --- |
| walk | all, everywhere | 22 or more | 23 | 12 | 12 | 10 |
| sprint | all, everywhere | 15 | 16 | 6 | 6 | 4 |
| sprint jumps | all; on the shortest way to arena 2 one of two and four of five | 10 | 11 | 3 | 3 | 1 |

**A win.** Tick 0: the notes as a chord; the bar of 1 and 2 begins to lift
(`win_lift`). Ticks 1 to 3: the marks flash white, by light added over them,
and the calm colours run outward from the marks as after a count. The gate
begins to open `win_lead` ticks after the win: the way is free at tick 11,
11, 12, 12 and 14.

**A loss.** The red goes out at once, without a flash. The bar lifts, and the
gate opens as after a win.

**The slam** begins in the tick in which the fight starts. The marks turn red
in the tick in which the leaves have met.

## 6. Sounds

Only events that `sound_volumes.json` lists; the names were checked, no clip
was heard. All pitches and volumes are first guesses for the owner's ear. A
voice at the middle of the gate, slider of the blocks. Names in brackets are
in `Sound` today; all others are new.

`Audio::play_sound_at` has no volume of its own for a single play: each
`Sound` has one. The gates need one for each play, so there is a new call
beside it (section 11, unit 1).

The tune: pitches 0.50, 0.595, 0.749, 0.667, 1.00 (root, third, fifth,
fourth, octave). After four notes it hangs in the air.

| Gate | Notes on | Volume |
| --- | --- | --- |
| 1 | `block.note_block.xylophone`: dry wood, a little silly | 0.35 |
| 2 | `block.note_block.cow_bell` | 0.35 |
| 3 | `block.note_block.iron_xylophone` | 0.4 |
| 4 | `block.note_block.chime` (`RitualChime`) | 0.45 |
| 5 | `block.note_block.bell` (`GateNote`), under it `block.note_block.harp` | 0.5, 0.3 |

Opening, by its tick (event, pitch / volume):

| Gate | Tick | Sound |
| --- | --- | --- |
| 1 | 0 | `block.wooden_door.open` 0.6 / 0.5: it sticks |
| 1 | 2, 4 | `block.wooden_trapdoor.open` 0.55 / 0.35 |
| 1 | 7 | `block.fence_gate.open` 0.7 / 0.8: it gives way |
| 1 | 11 | `block.chain.hit` 0.6 / 1, and `block.wood.break` 0.6 / 0.3 |
| 1 | 13 | `block.chain.hit` 0.9 / 0.3 |
| 2 | 0 | `block.chain.place` 0.8 / 0.4 |
| 2 | 1 | `block.wooden_door.open` 0.55 / 0.8 |
| 2 | 13 | `block.heavy_core.place` 0.7 / 0.3 |
| 3 | 1 | `item.axe.scrape` 0.6 / 0.7 |
| 3 | 5 | `block.grindstone.use` (`GateMoves`) 0.7 / 0.6 |
| 3 | 5, 8, 11 | `block.crafter.craft` 0.5 / 0.4 |
| 3 | 15 | `block.heavy_core.place` 0.6 / 0.6 |
| 4 | 0 | `block.conduit.activate` 1.2 / 0.5 |
| 4 | 1 | `block.bubble_column.whirlpool_inside` 0.8 / 0.6 |
| 4 | 16 | `block.amethyst_block.chime` (`Chime`) 0.8 / 0.5 |
| 5 | 0 | `block.respawn_anchor.charge` (`LoomTakes`) 0.8 / 0.7 |
| 5 | 1 | `entity.player.attack.sweep` (`Sweep`) 0.5 / 0.7 |
| 5 | 5 | `block.beacon.activate` (`LightReturns`) 0.8 / 0.6 |
| 5 | 5 | `block.grindstone.use` (`GateMoves`) 0.45 / 0.6 |

The slam, by its tick:

| Gate | Tick | Sound |
| --- | --- | --- |
| 1 | 5 | `block.wooden_door.close` 0.55 / 1, `block.wood.break` 0.5 / 0.35 |
| 1 | 7 | `block.wooden_door.close` 0.8 / 0.25: it springs back |
| 1 | 14 | `block.wooden_trapdoor.close` 0.8 / 0.8: the plank |
| 1 | 16 | `block.wooden_trapdoor.close` 0.9 / 0.3 |
| 2 | 6 | `block.wooden_door.close` 0.5 / 1 |
| 2 | 10 | `block.iron_trapdoor.close` 0.6 / 0.8: the drawbar |
| 3 | 5 | `block.iron_door.close` 0.5 / 0.9 |
| 3 | 7 | `item.trident.hit_ground` 0.8 / 0.9: the sword |
| 4 | 0 | `item.trident.riptide_1` 0.8 / 0.6 |
| 4 | 7 | `block.heavy_core.place` 0.5 / 0.8 |
| 4 | 8 | `entity.elder_guardian.ambient` 0.7 / 0.35 |
| 5 | 5 | `block.anvil.land` 0.5 / 0.3 |
| 5 | 6 | `item.firecharge.use` 0.6 / 0.6 |

No sound of a zombie at the first gate: `entity.zombie.attack_wooden_door`
would have him look for one behind the door.

- A soft closing (nobody near any more): the first sound of the slam at half
  its volume when the leaves meet, and no more. No bar, no red.
- A win: the notes of the gate at once as a chord, `block.bell.resonate` 0.8
  / 0.5 under it; for gate 1 `block.wooden_trapdoor.open` 0.7 / 0.5 at 2 as
  the plank goes up, for gate 2 `block.iron_trapdoor.close` 0.8 / 0.4 at 1.
  Then the sounds of the opening, `win_lead` ticks later. Both gates of the
  arena open, and only the one that is nearer to him is heard.
- A loss: `block.beacon.deactivate` (`RitualBroken`) 0.7 / 0.6.
- The new clips are decoded when he first comes to a stronghold, as
  `Audio::ready_fight` does it for the dragon, not at the start.

## 7. Rules

**Which arenas, and the way out.** All three arenas of level n have gate n,
at the entrance and at the exit. The way out gets it too: it has to be shut
in a fight today as well, and a grate that pops up beside such a gate would
look left over; in the fight one has it before one's eyes, and that it opens
by itself is what a win looks like. Its marks count the level, never the
arena.

**A stronghold with 3 or 4 levels** leaves out the upper ones (design 8.5)
and its levels keep their numbers, so its first gate has 3 or 2 marks. That
agrees with the braziers of its hall, its theme and its waves. The lead
tells the owner.

### Which rule goes first

A gate asks these questions in every tick, from the top, and the first one
that says yes decides:

| | Question | Then |
| --- | --- | --- |
| 1 | Does a fight run in its arena? | barred. Nothing opens it, a body in its opening neither |
| 2 | Is a body in the opening, his, a creature or a thing? | open, or it goes on opening |
| 3 | Was its arena won, and has he not left it since? | opens the whole way and stays so |
| 4 | Was a fight in it lost less than 40 ticks ago? | open |
| 5 | Is he near enough (below), alive and no spectator? | open; shuts 40 ticks after the last yes |
| 6 | else | shuts softly: its opening backwards, at half the pace |

- **Near** is the straight distance on the floor from his body to the box of
  the opening: 6 blocks for gates 1 and 2, whose leaves swing towards him,
  and 4.5 for 3 to 5; and in height the gate and one block more. The rule of
  the ship, a box blown up on both axes, would call the gates of the corner
  rooms as soon as he comes in, and the tune would never be heard whole
  there.
- **It wakes** when he is in the room before it or in the opening that leads
  there. If its arena is not won yet it counts, else it wakes in 8 ticks and
  without notes. It counts once for each visit of the room. The gate at the
  way out never counts: while he is in the arena it is red, or won. It
  sleeps again when he has left the room and it is shut.
- **A fight starts** as today (R534: he stands on the floor of the arena and
  his body is clear of the gates). In that tick the 24 cells are solid. The
  picture of the slam follows, 5 to 7 ticks, then the bar, and red.
- **Peaceful**: no fight, so it never shuts on him; the flash of a win, once.
- **A spectator** calls and holds no gate.
- What shuts, what opens and when a wave begins is not touched: only the
  picture of it is new. `Fight`, `FightTable`, `restart_level` stay as they
  are, and so does `arena_here`.

### Leaning on a barred gate

`stronghold_place` answers by the cell in which the middle of his body is,
and `advance_fight` ends a wave as lost when that cell is no floor of the
arena. So a shut gate must keep his middle out of its cell. Half a player is
0.3.

| Shut shape across the cell, in 16ths | Free on his side | His middle |
| --- | --- | --- |
| 6 to 10, as the ship's gate | 0.375 | 0.075 inside the gate: the wave is lost |
| **4 to 12** | 0.25 | 0.05 before it: the wave goes on |
| 0 to 16, as the grate of today | 0 | 0.3 before it, but arrows stick in the air |

A pearl that is thrown at it from inside sets him down as near, so the same
holds. All that bars gates 1 and 2 lies behind that face (z -7.8 at the most,
the face is at -8), so he never stands in the plank.

### Lines for a hand on a barred gate

One for each gate, in the manner of the ship's "It has no handle. It is
waiting for a light.":

1. "It is one plank and one nail. It holds."
2. "The bar lies in its irons. Finish what you began."
3. "The champion's sword is in the bolt."
4. "The guard looks past you, at what stands behind you."
5. "The fifth stroke is not yours yet."

Only for two empty hands, and it never takes the click from an item: with a
shield, a bow or food in either hand the gate answers nothing, and the item
does its work. It comes at most once in 40 ticks.

### On the wrong side

Outside during a wave there is nobody: who leaves the arena ends it in the
next tick (R670), so the red dies and the gate opens as he looks. Who comes
to an exit from behind, by a pearl or a command, finds that it opens to him,
as the air does today, and the fight begins when he steps in. So no gate can
ever lock anybody in or out except in a fight, as now.

### Worlds of today

The blocks are set by the pass that already runs (`reconcile`), for old and
new land alike. The writer keeps writing air, so no plan and no hash changes
for the gates. The pass runs in the tick in which a chunk is there, before he
can see it. **It keeps `Open` of a cell that is already the right gate**, and
writes a shut one anywhere else; in a cell in which a body stands, an open
one.

| State of a level | What happens |
| --- | --- |
| never entered; begun; won; begun anew after a death | the gates stand there shut; the record says whether they count or only wake |
| saved in the middle of a fight | the cells hold Warded Grates; the pass turns them into gates. On load no fight runs, so it is lost as today; he stands on the floor, the fight starts anew, the gates slam |
| he, a creature or a thing stands in the opening | the gate comes open and waits for him |
| something of his was built in an opening | cannot last today: the pass clears those cells every second. Nothing new is lost |
| corbels and pier columns in corner and reward rooms | `HallMend` sees masonry where the plan has air and brings the room to the plan, whole, when he is not in it and no chest is walled in |
| corbels on the arena side | arenas are no part of `HallMend`. The pass takes away those cells only while they hold relief masonry, and not during a fight |
| a torch or a sign of his on a corbel | written without the work of neighbours, as `mend_hall` does it: it stays where it is |

Nobody can place or break that masonry, so where it is taken away it had
stood since the land was written. Lamps never sit in a corbel or in a pier
(the critic read the lamp code), so no light is lost.

Nothing else is saved. Rest, count, red, swing and ticks are of the session.
A world saved in the middle of a movement has a gate that is open or shut.

## 8. Blocks and states

`BlockKind::TallyGate`, "tally_gate", "Tally Gate", appended as the last kind
and in a last table, as R632 did it, so no saved state changes its number.

| Property | Values | Meaning |
| --- | --- | --- |
| `HorizontalFacing` | 4 | the side of the arena (bars and the swing need a side) |
| `TallyCell` (new), key "cell" | 0..11 | from the lowest row up, in a row towards the larger coordinate |
| `Marks` (new), key "marks" | 1..5 | the level |
| `Open` | 0, 1 | whether a body may pass |

480 states of the 65,536 there may be. Unbreakable, no item, no drop, opacity
0, no emission, no spawn floor. Shut: a pane from 4 to 12 of 16 across the
wall, for bodies, arrows and the aim alike. Open: the empty shape. The heart
is cell 7 (row 2, middle), and the default state is `facing=north, cell=7,
marks=1, open=false`.

It has no model in the mesh of a section and no mount: all gates that a frame
draws are listed by the session (`Scene::tallies`). A gate that somebody sets
with a command somewhere else is solid and cannot be seen. That is meant.

It must not be masonry for `hall_mend.rs` (`is_ours`), or a mended room would
eat its gates.

## 9. Constants, all APPROX

Those that the owner may want to change stand side by side in
`crates/core/src/tally_sight.rs`; one value for each gate from 1 to 5 where
there are five.

| Constant | Value | Meaning |
| --- | --- | --- |
| `TALLY_NEAR` | 6, 6, 4.5, 4.5, 4.5 | blocks at which a gate is called, straight |
| `TALLY_LEVEL` | 1 | blocks over and under the gate at which it still is |
| `TALLY_LINGER` | 40 | ticks it stays open after the last call, and after a loss |
| `TALLY_COUNT_STEP` | 5, 5, 4, 3, 3 | ticks from one stroke to the next |
| `TALLY_AFTER` | 8 | ticks in which the rest of the gate wakes |
| `TALLY_FREE` | 8, 7, 10, 10, 12 | tick of the opening at which a body may pass |
| `TALLY_LEAD` | 3, 4, 2, 2, 2 | ticks from a win to the opening |
| `TALLY_FLASH` | 1 to 3 | ticks after a win in which the marks are white |
| `TALLY_PICTURE_TICKS` | 4 | ticks of one picture of fire and water |
| `TALLY_WIDE`, `TALLY_HIGH`, `TALLY_HEART` | 3, 4, 7 | cells, and the middle one |
| `TALLY_LEAF` (block_shapes.rs) | 4 to 12 | sixteenths of the shut shape |
| `TALLY_HALO` | 0.03, 0.16, 0.16, 0.18, 0.15 | light of the skirts awake |
| `TALLY_HALO_WAVE` | 0.14, 0.16, 0.16, 0.18, 0.15 | the same in a wave |
| `TALLY_HALO_REST` | 0, 0.05, 0.05, 0.05, 0.05 | the same at rest |
| halo colours | 96 8c 78, ff be 5a, 78 ff a0, 5a d7 ff, ff 96 30 | awake; in a wave ff 3c 1c |
| skirt, floor | 13 texels, 2.25 blocks | how far the halo reaches |
| `TALLY_WHOLE`, `TALLY_FAR` | 24, 48 | blocks within which a gate has its edges, and is drawn |
| `TALLY_HEIGHT` | 9 | blocks of height between him and the floor of a drawn gate |
| lines | 40 | ticks between two answers to a hand |

## 10. Cost

- **Atlas**: 273 tiles of pictures and 371 that glow (`tools/export.py`),
  644 in all, eleven rows of 64, 2.6 MB and a third more for its levels.
  They need a section of their own at the end of the sheet, as joined glass
  has: a block has only 16 roles. A tile of which no texel shines in a look
  is not made.
- **One gate, whole** (`tools/cost.py`; what looks away left out):

| Gate | Edges | Faces | Glowing faces | Sum |
| --- | --- | --- | --- | --- |
| 1 | 157 | 54 | 2 | 213, and 18 of the chain |
| 2 | 118 | 54 | 4 | 176 |
| 3 | 365 | 51 | 13 | 429 |
| 4 | 214 | 48 | 32 | 294, and 12 bubbles |
| 5 | 440 | 88 | 58 | 586, and 7 of the cut |

- **Which gates are drawn how.** By rooms, since most of them stand behind
  walls. Whole: the gates of the room he is in; and those of the next room
  while the passage between is open, which a gate is while it is not shut,
  and a door always. Faces without edges: the other gates of the same level,
  which he may see through a window over the Well. Nothing: all others, and
  whatever lies outside the view, farther than 48 blocks or more than 9
  blocks higher or lower. Farther than 24 blocks no gate has edges.
- At level 5 that is 2 whole gates and 4 without edges in a fight, about
  1,760 quads, and 4 whole and 2 without in the middle of an arena just won,
  about 2,640; less what lies outside the view. Counted, not measured. Unit
  5 holds it against `--frame-bench` before and after. If it shows, the
  edges of the next room go first.
- Build each model once for a gate and keep it; a frame only moves it.
- The session looks at the 6 gates of one level, not at 30.

## 11. Building it, in units

Names and signatures are proposals that the units share; a unit that has to
change one tells the others. One type in a file, as everywhere. Each test is
called rNNN_ with the row that the lead gives.

### Unit 1: block, measures, sounds (content, core, audio, player). First

```rust
// core/src/tally_sight.rs: the constants of section 9, and
pub struct TallySight {
  /// The middle cell of the lowest row.
  pub foot: BlockPos,
  /// The side of the arena.
  pub arena: Direction,
  /// 1 to 5.
  pub level: u8,
  pub moves: TallyMove,
  /// Ticks into `moves` at the last tick and at this one.
  pub ticks: (f32, f32),
  pub light: TallyLight,
  /// Whether it is drawn with its edges.
  pub whole: bool,
}
/// The twelve cells in the order of `PropertyKey::TallyCell`.
pub fn tally_cells(foot: BlockPos, arena: Direction) -> [BlockPos; 12];

// core/src/tally_move.rs
pub enum TallyMove { Shut, Open, Opening, Closing, Slam, Barred, Won }

// core/src/tally_light.rs. The ticks are since it began.
pub enum TallyLight {
  Rest,
  /// Strokes lit, and ticks into the next one.
  Count { lit: u8, ticks: f32 },
  Waking(f32),
  Awake,
  Wave,
  Won(f32),
  Lost(f32),
}

// core/src/tally_track.rs: the tables of section 5.
pub enum TallyTrack { Leaf, Side, Sag, Bolt, Bar, Sheet }
/// Where `track` of gate `level` is `tick` ticks into `moves`, in texels or
/// degrees. After its last tick it rests.
pub fn tally_track(
  level: u8, moves: TallyMove, track: TallyTrack, tick: f32,
) -> f32;

// content: BlockKind::TallyGate; PropertyKey::{TallyCell, Marks};
pub const TALLY_GATE: &'static [PropertySpec];      // property_spec.rs
BlockModel::TallyGate                               // required_keys
const TALLY_LEAF: (u8, u8) = (4, 12);               // block_shapes.rs

// audio/src/audio.rs, device_output.rs: as `play_sound_at`, `level` times
// as loud.
pub fn play_sound_level_at(
  &self, sound: Sound, pick: u64, pitch: f32, level: f32,
  place: VoicePlace,
);
pub fn ready_tallies(&self);                        // as `ready_fight`
impl Sound { pub fn is_of_tally(self) -> bool; }

// player/src/player_event.rs, for a use of a TallyGate that is shut with
// both hands empty. With something in a hand the use goes on to the item.
PlayerEvent::TallyTouched { pos: BlockPos }
```

25 new sounds stand before those of the dragon, as R692 did it;
`Sound::COUNT` is 79 today and 104 then. The new ones: the four of the
notes, door open and close, trapdoor open and close, fence gate open, wood
break, chain hit and place, heavy core, iron trapdoor, iron door close, axe
scrape, crafter, trident ground, conduit, whirlpool, riptide 1, elder
guardian, anvil, fire charge, bell resonate. Tests: states, shape, light,
earlier numbers, tables.

### Unit 2: the picture (render). After 1

```rust
// render/src/tally_art.rs; the files by include_str!.
pub(crate) struct TallyArt {
  pub(crate) inks: Vec<TallyInk>,
  pub(crate) parts: Vec<TallyPart>,
}
/// The art of gate `level`, read once.
///
/// # Panics
///
/// When a file is not what its head says, with its line.
pub(crate) fn tally_art(level: u8) -> &'static TallyArt;

// render/src/tally_part.rs
pub(crate) struct TallyPart {
  name: &'static str, x: i32, y: i32, wide: usize, high: usize,
  front: f32, back: f32, group: TallyGroup, arena: bool, flat: bool,
  /// The ink of each texel, row by row; 0 is a hole.
  texels: Vec<u8>,
}

// render/src/tally_model.rs: faces and edges of a part, made once.
pub(crate) struct TallyModel { faces: Vec<TallyFace>, edges: Vec<TallyFace> }

// render/src/tally_gate.rs
/// Records the gate `sight` as `eye` sees it at `scene.partial_tick`.
pub(crate) fn push_tally_gate(
  batch: &mut TexturedBatch,
  glow: &mut GlowBatch,
  scene: &Scene<'_>,
  sight: &TallySight,
  eye: Vec3,
);

// render/src/scene.rs: all gates that a frame draws, and no others.
pub tallies: &'a [TallySight],
```

Of two faces in one plane the first stays, on both ways of drawing, so the
glow is pushed before the picture and from the same corners, as
`wing_gate.rs` does it. Cutting a glowing quad (a stroke that fills, the
rectangle of the waking) cuts its texture coordinates with it. Hold it to
`out/flats.png`, `place1.png` to `place5.png` and the films.

### Unit 3: the gate in the session (game). After 1, beside 2

```rust
// game/src/tally_gate.rs
pub(crate) struct TallyGate {
  /// Site, level and arena.
  pub(crate) key: (u32, u8, u8),
  pub(crate) is_exit: bool,
  pub(crate) foot: BlockPos,
  pub(crate) arena: Direction,
}
impl TallyGate {
  pub(crate) fn room(&self) -> Aabb;
  pub(crate) fn is_called_by(&self, body: &Aabb) -> bool;
  /// The room through which the leaves of 1 and 2 swing.
  pub(crate) fn arc(&self) -> Option<Aabb>;
}

// game/src/tally_told.rs: the rules of section 7, the first one first.
pub(crate) enum TallyTold { Barred, Held, Won, Lost, Called, Quiet }

// game/src/tally_motion.rs: knows neither the world nor who comes.
impl TallyMotion {
  pub(crate) fn resting(level: u8, open: bool) -> TallyMotion;
  /// Goes on by one tick. `seen` is whether he is in the room before it,
  /// `counts` whether its arena is not won, `jumps` whether a body is in
  /// its arc. Returns what is heard.
  pub(crate) fn step(
    &mut self, told: TallyTold, seen: bool, counts: bool, jumps: bool,
  ) -> Vec<TallyVoice>;
  pub(crate) fn is_free(&self) -> bool;
  pub(crate) fn sight(&self, gate: &TallyGate, whole: bool) -> TallySight;
}
// game/src/tally_voice.rs
pub(crate) struct TallyVoice { sound: Sound, pitch: f32, level: f32 }

// game/src/session/tallies.rs
impl Session {
  /// After `tick_stronghold_blocks` and before anybody moves.
  pub(super) fn tick_tallies(&mut self);
  pub fn tally_sights(&self) -> Vec<TallySight>;
  fn told(&self, gate: &TallyGate) -> TallyTold;
  fn is_whole(&self, gate: &TallyGate) -> bool;
  pub(super) fn touch_tally(&mut self, pos: BlockPos);
}

// game/src/stronghold_cells.rs, as today but for gates in place of grates:
pub fn reconcile(
  &self, world: &mut World, entry: &StrongholdEntry,
  running: Option<(u8, u8)>, bodies: &[Aabb],
) -> u32;
pub fn set_gates(
  &self, world: &mut World, level: u8, arena: u8, closed: bool,
) -> u32;
```

The first change must be `reconcile`, or it clears the gates every second.
`set_gates` with `closed` in `maybe_start_fight` makes 24 cells solid in the
tick of the start, as today. `finish_fight` must not open the cells any more:
it notes the win or the loss for the two gates, and they free their cells by
their own ticks. A body in the opening cannot be there at that time.

### Unit 4: clear walls (gen, one line in game). Free of all others

```rust
// gen/src/builder_gate.rs, called in `PlanBuilder::build` after `lamps`:
/// Takes away the corbels over the gates and the three pier columns that
/// stand before them. After the lamps, so that no lamp point moves: old land
/// finds the lamps of its arenas by these points.
pub(crate) fn clear_gates(&mut self);
/// The cells over the gates, on the side of the arenas, that `clear_gates`
/// has made air: for the pass over old land.
pub fn crown_cells(plan: &StrongholdPlan) -> Vec<BlockPos>;
```

Columns: u -12, v -17 before arena 2; u 17, v -12 before arena 3; u 17, v 12
in the reward room. What `stepped_row` calls the pier (`Relief`, seven cells
up from the foot) becomes air there; the foot stays. `HallMend` then brings
corner and reward rooms of old land to the plan by itself; `crown_cells` go
in the pass of unit 3, only while they hold relief masonry and no fight
runs.

### Unit 5: join and read

As compiler first; then as the owner, from the hall door of level 1 to the
reward room of level 5, in new land and in a world of today that is half
played; both ways of drawing; `--frame-bench` before and after at the middle
of arena 2 of level 5, won, both gates open.

2 and 3 can go side by side after 1; 4 is free. Without 4 the gates work,
with corbels in their crowns and strokes behind the piers. For the lead: the
row in architecture.md, the README files, the counts of kinds, states, sounds
and tiles.

## 12. Tests

**Art and measures**

- Every row is as wide as its part says; every letter has an ink; the
  checksums of the files are those of section 4.
- The marks of gate n shine at the x of section 3, 4 texels to each side,
  and nowhere else in the band (the chalk is a hand's work: 5 to each side);
  gate 5 has four and the cut. No ink of `mark` and `fire` is brighter than
  ffe890: white is for `cut`.
- A stroke at rest and light 9 is at least 5 times as bright as what lies
  beside it.
- No texel of `slab` and `slash` within 2 of x + y = 112 is dark.
- The tables begin and end at rest; SHUT begins where OPEN ends; the bar of
  1 is across at tick 14 of the slam, that of 2 at 10; the wheels of 3 turn
  2 to 1.
- Nothing of gates 1 and 2 that moves is ever beyond z -8, on the side of the
  arena, in any tick of any table.

**Block**

- 480 states; all earlier states keep their numbers; shut stops a body, an
  arrow and a pearl; open stops none; light is the same in all states; saved
  text comes back.

**Rules**

- A body is pushed against each of the 6 gates of a level from inside for 40
  ticks: the fight still runs. The same with a pearl thrown at it.
- Opens from both sides at the distance of section 9 and not half a block
  farther, straight and aslant; not from the level above or below.
- The order of the six questions, each against the one after it.
- A sprint from the way out of arena 2 to arena 3 at level 5: all five notes
  are played before the gate parts. A sprint jump: the same, the last ones as
  a quick run.
- Never shuts on a body, a creature or an item; turns round midway; a body in
  the arc at the call makes the leaf jump to its end.
- A fight start makes 24 cells solid in the same tick; nobody opens a barred
  gate; the red comes after the leaves have met.
- A win: both gates are free by tick 15 and stay open until he is out; a loss
  by death, pearl, command and leaving the game; Peaceful; a spectator.
- It counts once for each visit, and without notes when won.
- A hand: each line; no line with something in either hand, and a shield is
  raised and a bow drawn while the aim is on a barred gate.

**Old land**

- Grates of a saved fight; a level half won; a chest beside a pier; a sign on
  a corbel; a body in the opening as the chunk comes; a second pass changes
  nothing; the pass does not shut an open gate.
- From the way out of arena 1 and of arena 2 a ray reaches the head and the
  middle of every stroke of the gate ahead, and from two blocks on its foot
  too (as `tools/rays.py` does it).

**Drawing**

- Both ways of drawing show the same; a gate of another level costs nothing;
  a gate behind a shut gate has no edges.

Tests of today that change: `gates_are(.., WardedGrate)` in `fights.rs` (5
places) and those that expect air before and after a fight;
`r541_t10_every_wall_of_an_arena_or_a_hall_breaks_at_least_every_4` (without
a corbel 8 plain columns lie between the pilasters over a gate, 6 are
allowed: the crown of a gate must count as a break);
`r629_what_the_stronghold_changes_by_itself_is_left_alone` (add the new
kind); counts of kinds, states, sounds and atlas tiles (`r450`). `r544` must
stay as it is: no lamp moves.

## 13. Pictures

| File in out/ | Shows |
| --- | --- |
| show_1_five.png | all five awake, and asleep from 12 blocks |
| show_2_coming.png | each as one comes: 12 blocks, 7 blocks, opening at 3.6 |
| show_3_fifth_opens.png | the fifth opening in eight steps |
| show_4_first_opens.png | the first: it sticks, flies open, slams, the plank falls |
| show_5_wave.png | all five from the arena, a wave on; and over the whole arena |
| show_6_count.png | how each gate counts itself as one comes near |
| five.png, five_wave.png | the same as 1 and 5 at the size of the screen |
| place1.png to place5.png | each from 3, 7, 12 blocks: shut, half open, wave |
| film1.png to film5.png | opening from outside, slam from inside, a win, by ticks |
| count.png | as show_6, with more ticks |
| aslant.png | from the side: the depth of the parts |
| third.png | before arena 3: the pier as it stands, and one block high |
| flats.png | all five flat in three looks, drawn from the exported files |
| ideas.png, ideas_far.png | the three first ideas for the marks |

What the pictures leave out: smooth light and shadows in corners, fog, the
exact places of lamps (set by hand at the least light that the plan allows),
the corbels (taken as gone), creatures, the breath of the red, the flicker
of the lamps, the blink of the helm, and the way in which the colours run
after a win (there they change at once).

## 14. After the critic

He found the idea right and asked for sixteen changes. All are made, and some
in another way than he said, with the reason:

| He asked | Done |
| --- | --- |
| a thicker shut shape | 4 to 12 of 16; the figures are in section 7 |
| leaves that do not slam through him | they swing out of the arena, called at 6 blocks. Then a plank before the posts would hold nothing: it now turns on a nail in the door, behind two laths |
| the pier of arena 3 and its twin | done, and a third one: arena 2 has the same fault (`tools/rays.py`) |
| a count that can finish | all four of his points; at a sprint it is always done (section 5) |
| the shut eye of 5 | an almond with one rim for all pictures. His lid over two thirds with lashes under its line was drawn: from below it was a grin with teeth. So the lid covers the whole ball down to the green slit, and five lashes hang over the rim |
| fire, and white for the fifth alone | ten tongues, three tones, four pictures; the strokes end at ffe890 |
| no black outlines on 5 | gone; seven rays, five texels wide at the foot |
| the seam in the cut | light in the stone beside it, and a strip before the steps |
| crest and small wheel of 3 | a fan of 25 bristles; 8 and 16 teeth at the same distance |
| gate 2 not mirrored | 44 of 100 texels equal their mirror image, before 79 |
| the two jokes of 1 | heels 7 texels apart under the beam; a smear in two flat tones |
| gate 4 above gate 3 | light on the silver, greater waves, whole thorns, no specks, water |
| the bang of 1 | a chain that one sees go tight; no sound of a zombie |
| order, length of a win, a hand | section 7; free by tick 14 at the latest |
| cost by rooms | section 10; edges of flat parts are gone too, 586 quads and not 1,070 |
| export.py must not write on import | it has a guard, and the checksums stand in section 4 |

Not done as asked: from the way out of arena 2 a ray to the foot of every
stroke. The edge of the upper floor hides most feet there, not the pier. Head
and middle are free, and the feet from two blocks on.
