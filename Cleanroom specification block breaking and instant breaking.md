# Cleanroom specification: block breaking and instant breaking

Dec 3, 2026 · @Asger

## Scope and provenance

This document specifies how one block is broken by a survival-mode player holding the attack input, and exactly when a block breaks instantly. It describes Java Edition 1.21.x.

**In scope:** the speed pipeline, the breaking rule, progress over time, the break delay, instant breaking, tool wear, and how a server validates a break.

**Out of scope:** per-block hardness and tool tables (they are in the separate data file), drops and loot, sounds and particles, Bedrock Edition, adventure-mode restrictions, area tools, and modded tools.

**Provenance.** The numbers and rules marked as stated come from public wiki pages I opened (listed under Sources). I consulted no game code. Many rules the pages do not state come from my general knowledge of the game, and I cannot audit where that knowledge comes from. Every such rule is tagged **(V)** for verification in the running game; section 12 lists them with the test that settles each. If your cleanroom needs strict provenance, treat every (V) rule as a hypothesis until that test passes.

**Conventions.** Rules are stated as observable behaviour. "Must" marks behaviour the implementation has to reproduce. All timing is in ticks (a tick is one fixed simulation step of 1/20 second, so 20 ticks is 1 second).

## Terms

Each term is defined once here and used in exactly this sense below.

| Term | Meaning | Why it matters here |
| --- | --- | --- |
| Tick | One fixed simulation step, 1/20 second. | All breaking is evaluated once per tick; times are whole ticks. |
| Hardness | A fixed number per block type. 0 means trivial, larger means slower, -1 means unbreakable. | The main divisor of the breaking rule. |
| Target | The block the player's crosshair points at while the attack input is held. | Progress belongs to one target; changing target loses it. |
| Attack input | The button or key bound to attack and break. | Holding it is what advances progress. |
| Tool | The item in the main hand, or the bare hand when empty. | Supplies the base speed. |
| Tool class | Pickaxe, axe, shovel, hoe, sword or shears. Each class is meant for a family of blocks. | A tool is only fast on blocks of its own class; elsewhere it is as slow as a bare hand. |
| Tier | Material grade of a tool: wooden, golden, stone, iron, diamond, netherite. Sets base speed and harvest level. | Different speeds and different blocks it may harvest. |
| Harvest level | A rank 0 to 3: wooden and golden 0, stone 1, iron 2, diamond and netherite 3. | A block may demand a minimum level before it counts as correctly mined. |
| Correct tool for drops | True when the block has no tool requirement, or the tool matches its class and meets its harvest level. | Chooses the divisor 30 (true) or 100 (false), which is a 3.33 times speed difference. |
| Base speed | The tool's speed on this block before player modifiers. 1 for a bare hand. | Starting value of the pipeline. |
| Effective speed | Base speed after all player modifiers in section 5. | The speed used in the breaking rule. |
| Damage per tick | Effective speed divided by hardness divided by the divisor. A unitless fraction of a block broken per tick. | Reaching 1 means the block breaks; this is the core quantity. |
| Progress | Running total of damage per tick since the break began. Starts at 0. | The block breaks when it reaches 1. |
| Instant break | A break that completes on the tick the attack input starts, with no progress phase and no delay afterwards. | The subject of section 8. |
| Break delay | A cooldown of 6 ticks after a non-instant break during which no new break may begin. | Instant breaks skip it, which is what makes them fast. |
| Efficiency | An enchantment on the tool that adds `level^2 + 1` to speed (levels I to V add 2, 5, 10, 17, 26). | Raises speed only where the tool is already faster than a bare hand. |
| Haste | A status effect that raises speed 20 percent per level. | Multiplies after Efficiency, so it scales the bonus too. |
| Conduit Power | A status effect from a nearby conduit block that acts as Haste. | Only the higher of Haste and Conduit Power applies; they do not stack. |
| Mining Fatigue | A status effect that sharply cuts speed (levels I to IV). | Can undo an otherwise instant break, except for hardness 0. |
| Aqua Affinity | A helmet enchantment that cancels the underwater speed penalty. | Without it, a submerged head slows breaking 5 times. |
| Head submerged | The player's eye position is inside water. | Triggers the underwater penalty. Standing in shallow water with the head clear does not. |
| On ground | The player is standing on a solid surface, not jumping, falling, flying or swimming. | Being off the ground slows breaking 5 times. |
| 32-bit float | A binary number format with about 7 decimal digits of precision. | Instant breaking is a comparison against exactly 1; the precision decides edge cases (section 8.5). |

## Inputs

The breaking rule reads three groups of inputs, re-read every tick so a change mid-break takes effect on the next tick **(V)**.

**From the block.**

- Hardness: a number, 0 or larger, or -1 for unbreakable.
- Requires-correct-tool: a yes/no flag. Stone, ores and metal blocks say yes; dirt, wood and wool say no.
- Minimum harvest level, when the flag is yes: 0, 1, 2 or 3 (section 4). Some blocks (reinforced deepslate) demand a level no tool has.
- Tool class the block is meant for, which decides which tools get a speed bonus on it.

**From the tool.**

- A list of rules. Each rule names a set of blocks, an optional speed, and an optional flag saying the tool is correct for drops on them. For a given block the first rule that supplies a speed wins, and separately the first that supplies the flag wins.
- A default speed, 1 unless stated, used when no rule gives a speed.
- Wear per block broken: 1 for most tools, 2 for swords.
- Its Efficiency level, 0 to 5.

**From the player.**

- Haste level, Conduit Power level, Mining Fatigue level (each 0 when absent).
- Whether the head is submerged in water, and whether Aqua Affinity is worn.
- Whether the player is on the ground.
- Optional extension points that default to neutral: a block-break-speed multiplier (default 1), a submerged-mining multiplier (default 0.2, restored to 1 by Aqua Affinity), and a flat mining-efficiency bonus (default 0) **(V)**.

## Tool speed

Base speed is the tool's speed on the specific block. A tool is fast only on blocks of its own class; on any other block it behaves like a bare hand (speed 1).

| Tool | Base speed on blocks of its class | Harvest level |
| --- | --- | --- |
| Bare hand | 1 on everything | none |
| Wooden | 2 | 0 |
| Stone | 4 | 1 |
| Iron | 6 | 2 |
| Diamond | 8 | 3 |
| Netherite | 9 | 3 |
| Golden | 12 | 0 |

Golden is the fastest tool but has the lowest harvest level. That combination is why golden tools with Efficiency are the cheapest way to reach instant speeds on soft blocks.

**Shears.** 15 on cobweb and leaves, 5 on wool, 2 on vines and glow lichen, and 2 on every other block as stated by the public pages. The pages disagree on the general value (see section 12), so treat the "2 elsewhere" as **(V)**.

**Sword.** 15 on cobweb. The public pages state 1.5 on all other blocks, but I believe it is 1.5 only on plants, leaves, melon and pumpkin and 1 elsewhere **(V)**. Bamboo is a special case (section 10).

**Correct tool for drops.** The flag is true when any of these holds:

1. The block does not require a correct tool.
2. The tool is of the block's class and its harvest level is at least the block's minimum level.
3. A special pair applies: cobweb counts as correctly mined only by a sword or shears.

A bare hand is correct only under rule 1. A tool of the wrong class is correct only under rule 1 and has speed 1. This flag, not the speed, picks the divisor in section 6.

## Player speed modifiers

The effective speed `S` comes from applying these steps in this order. The order matters because Efficiency adds while the others multiply.

1. **Start** with `S` = the base speed from section 4.
2. **Efficiency.** If `S` is greater than 1 and the tool has Efficiency level `L` of 1 or more, add `L^2 + 1`. That is +2, +5, +10, +17, +26 for levels I to V. A bare hand or a wrong-class tool has `S` of 1, so Efficiency does nothing there.
3. **Haste or Conduit Power.** Let `H` be the higher of the two levels (0 when neither). Multiply `S` by `1 + 0.2 * H`. Haste I is 1.2, II is 1.4, III is 1.6.
4. **Mining Fatigue.** Multiply by 0.3 at level I, 0.09 at II, 0.0027 at III, and 0.00081 at IV and above.
5. **Head submerged** in water without Aqua Affinity: multiply by 0.2.
6. **Not on ground:** divide by 5.

Steps 5 and 6 stack, so a swimmer without Aqua Affinity breaks at 1/25 of ground speed.

Steps 1 to 3 and 5 to 6 follow the public pages. The exact position of Mining Fatigue relative to the water and air steps, and the treatment of the optional multipliers from section 3, is **(V)**. Only multiplications after step 2 commute, so the one order that changes results is Efficiency before Haste, which the pages' worked examples confirm: Diamond, Efficiency V, Haste II gives (8 + 26) x 1.4 = 47.6, not 8 x 1.4 + 26.

## The breaking rule

On every tick, the fraction of the block broken that tick is the damage per tick `D`, and a block breaks once the running total reaches 1.

```latex
D = \frac{S / h}{d}, \qquad d = \begin{cases} 30 & \text{correct tool for drops} \\ 100 & \text{otherwise} \end{cases}
```

`S` is the effective speed (section 5) and `h` is the block hardness. Divide `S` by `h` first, then by `d`. The order matters for precision (section 8.5).

- Hardness -1: `D` is 0. Progress never advances; the block cannot be broken in survival.
- Hardness 0: `D` is unbounded, so the block is always an instant break.
- Otherwise the block breaks on the first tick where progress is at least 1.
- In exact arithmetic the break takes the smallest whole number of ticks `n` with `n * D >= 1`, which is `ceil(1 / D)`. Seconds are ticks divided by 20.
- A bare-hand or wrong-tier break uses `d` of 100, which is why mining stone by hand takes 7.5 seconds while a wooden pickaxe takes 1.15.

Worked example: stone (hardness 1.5), wooden pickaxe (speed 2), correct tool. `D = 2 / 1.5 / 30 = 0.04444`, so `n = ceil(22.5) = 23` ticks, 1.15 seconds.

The number of ticks the real game takes can be one more than `ceil(1 / D)` in cases where `1 / D` is a whole number, because progress is added up in 32-bit floating point and the sum may land just under 1 **(V)**. Section 11 marks which vectors this affects.

## Breaking over time

The player is always in one of three states: **Idle**, **Breaking** (with a target, a remembered tool, and a progress value), or **Cooldown** (with ticks remaining).

1. **Start.** When the attack input goes down on a target and the player is not in Cooldown, compute `D` for that target now. If `D` is at least 1, the block breaks at once (section 8). Otherwise enter Breaking with progress 0. No progress is added on the start tick **(V)**.
2. **Each tick of Breaking** while the input is held, the target is unchanged and the held item is unchanged: compute `D` again with the current player state, add it to progress, and count the tick. If progress is now at least 1, the block breaks, the tool wears (rule 6), progress returns to 0, and the player enters Cooldown for 6 ticks.
3. **Reset.** Breaking ends and all progress is lost when the input is released, when the target becomes a different block or empty air, or when the held item changes (a different item or a different enchantment set) **(V for item change)**. There is no carry-over or decay: starting again on the same block begins from 0. Gaining or losing Haste, Fatigue or water contact mid-break changes `D` from the next tick; progress already made is kept **(V)**.
4. **Cooldown.** For 6 ticks after a non-instant break, no new break may start, even with the input held and a new target in view. The first progress tick on the next block therefore comes about 7 ticks after the previous break **(V for the exact count)**. Instant breaks do not start, shorten or extend a Cooldown, and while a Cooldown runs an instant target also waits **(V)**.
5. **Crack display.** While Breaking, the visible crack stage is `floor(progress * 10) - 1`, where -1 shows no crack and 0 to 9 show the ten crack images. Other nearby players see the same stage **(V)**. A hit sound and particles play on every 4th tick of Breaking **(V)**.
6. **Tool wear.** When a block breaks, the held tool loses its per-block wear (1, or 2 for a sword), unless the block's hardness is 0. This applies to instant breaks of blocks with hardness above 0 as well **(V)**. A bare hand never wears.

The delay in rule 4 is the single reason ordinary mining feels slower than the formula alone suggests. Section 8 explains how instant breaks avoid it.

## Instant breaking

A block breaks instantly when its damage per tick `D` is at least 1 on the tick the attack input starts. It then breaks on that same tick, with no Breaking state, no crack display, and no Cooldown afterwards.

### 8.1 The condition

With the correct tool for drops, a break is instant when effective speed `S` is at least `30 * h`. Without it, `S` must be at least `100 * h`. A bare hand has `S` of 1, so without a hardness-0 block it can never reach that.

### 8.2 Hardness 0

A block of hardness 0 breaks instantly with any tool or none, under any effects, in any position (airborne, underwater, Fatigue). `D` is unbounded, so no multiplier can bring it below 1. Torches, flowers, tall grass, saplings, redstone dust, TNT, slime blocks and honey blocks are of this kind. The data file's `instant` flag marks them.

### 8.3 Required speed by hardness

Speed needed for an instant break with the correct tool (`30 * h`):

| Hardness | 0.1 | 0.2 | 0.3 | 0.5 | 0.6 | 0.8 | 1 | 1.25 | 1.5 | 1.8 | 2 | 3 | 5 | 50 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Speed | 3 | 6 | 9 | 15 | 18 | 24 | 30 | 37.5 | 45 | 54 | 60 | 90 | 150 | 1500 |

### 8.4 One block per tick

If the attack input is held while the crosshair moves across successive instant blocks, one block breaks per tick. An instant break neither arms nor waits for the 6-tick Cooldown, so clearing a line of 20 instant blocks takes about 20 ticks, where 20 ordinary blocks that each need `n` ticks take about `20 * (n + 6)`. A Cooldown armed by an earlier ordinary break still has to run out first **(V)**.

### 8.5 Evaluation precision **(V)**

Instant breaking is a comparison of `D` against exactly 1, so the number format decides the edge cases. Evaluate in 32-bit floating point, rounding to 32 bits after every operation in sections 5 and 6, with hardness stored as the 32-bit value nearest its decimal. Compare `D >= 1.0` in that format. Do not use exact decimals or 64-bit doubles for this test.

Consequence: some cases that are exactly 1 on paper fall just short. Hardness 0.6 with `S` of 18 gives `D` of 0.99999994, which is not instant and takes 2 ticks. Hardness 0.3 with `S` of 9 behaves the same way. Cases that still pass: hardness 1 with `S` of 30 (`D` is exactly 1), and hardness 0.2 with `S` of 6. Test T1 in section 11 settles this in the running game.

### 8.6 Which tools can reach instant

The largest hardness that breaks instantly is `S / 30`. With Efficiency V on a tool of the block's class:

| Tier | Speed (Eff V) | No Haste | Haste I | Haste II | Haste III |
| --- | --- | --- | --- | --- | --- |
| Wooden | 28 | 0.933 | 1.12 | 1.307 | 1.493 |
| Stone | 30 | 1.000 | 1.2 | 1.4 | 1.6 |
| Iron | 32 | 1.067 | 1.28 | 1.493 | 1.707 |
| Diamond | 34 | 1.133 | 1.36 | 1.587 | 1.813 |
| Netherite | 35 | 1.167 | 1.4 | 1.633 | 1.867 |
| Golden | 38 | 1.267 | 1.52 | 1.773 | 2.027 |

Worked example: stone has hardness 1.5, so it needs `S` of 45. A diamond pickaxe with Efficiency V and Haste II has `S` of 47.6 and mines stone instantly. With Haste I it has 40.8 and takes 2 ticks.

Without enchantments, instant breaks exist only on a few soft blocks: snow layers with a stone or better shovel (`D` is 1.33 for stone), leaves with an iron hoe (`D` is 1) or with shears, and bamboo with a sword (section 10).

### 8.7 Penalties

Mining Fatigue, a submerged head and being airborne all divide `S`, so they can switch off an instant break. Diamond, Efficiency V, Haste II on stone gives `S` of 9.52 when airborne, so `D` is 0.21 and the break takes 5 ticks.

### 8.8 What an instant break still does

Drops, break sound, break particles, block update notifications and tool wear (section 7, rule 6) all happen as for an ordinary break. Only the progress phase and the Cooldown are skipped.

### 8.9 Creative and spectator

In creative mode every breakable block breaks on the first attack tick whatever the tool; holding a sword, trident or mace breaks nothing. Holding the attack input still breaks at most one block every 6 ticks **(V)**. Spectators break nothing.

## Authority and validation

This section applies only to an implementation with a separate client and server. A single-process implementation can skip it. Everything here is **(V)**.

The client runs the rules above to give instant feedback, but the server owns the world and decides whether a block really breaks. The server recomputes `D` from its own copy of the player's state and the block, never from a value the client sends.

1. **Start message.** The client reports that it began breaking a target. If the server computes `D` of at least 1, it breaks the block at once and confirms. Otherwise the server records the target and the tick the break began.
2. **Server tick.** Each tick, the server estimates progress as `D * (ticks since start + 1)`. When the estimate reaches 1 it breaks the block and confirms, even if the client sent nothing more. It also broadcasts the crack stage `floor(estimate * 10)` to other players.
3. **Finished message.** The client reports that its progress reached 1. The server accepts and breaks the block if its own estimate is at least 0.7. This tolerance absorbs network delay and rounding differences. Below 0.7, the server does not break the block yet and keeps ticking as in rule 2, and if the estimate never reaches 1 the client's block is restored to unbroken.
4. **Abort message.** The client reports it stopped or changed target. The server discards the record and clears the crack display.

Consequence for instant breaks: the client breaks an instant block immediately on its own prediction, but if the server disagrees (for example the player has Mining Fatigue the client has not yet learned about), the server restores the block and no progress is made.

## Special cases

- **Bamboo and bamboo sapling.** With any sword in hand they break instantly. Public pages give the sword a speed of 30 here, which makes `D` exactly 1 at hardness 1. A bug report says a sword with an empty tool definition still breaks bamboo instantly, so implement this as its own rule, not as a speed value **(V)**. Without a sword, bamboo has hardness 1 and is an axe-class block.
- **Cobweb.** Hardness 4. It drops only when broken with a sword or shears, both speed 15, so `D` is 0.125 and the break takes 8 ticks (0.4 s). By hand `d` is 100, so it takes 400 ticks (20 s).
- **Leaves.** Hardness 0.2, hoe class. Shears (speed 15) make `D` 2.5, an instant break. A wooden hoe takes 3 ticks, an iron hoe is instant.
- **Wool.** Hardness 0.8. Shears (speed 5) take 5 ticks; shears with Efficiency V have speed 31 and break wool instantly.
- **Tier too low.** If a block needs a higher harvest level than the tool has, the break still works but with `d` of 100 and no drop. Iron ore with a wooden pickaxe takes 150 ticks (7.5 s) and drops nothing.
- **Unbreakable.** Hardness -1 (bedrock, barrier, command blocks, end portal frames, and similar) never breaks in survival. Reinforced deepslate has hardness 55 and demands a level no tool has, so it always uses `d` of 100 and drops nothing **(V)**.
- **Breaks but drops nothing.** Monster spawners (hardness 5), trial spawners and vaults (50) follow the ordinary rule and give no block item.
- **Liquids.** Water and lava cannot be targeted by the attack input.
- **Game modes.** Survival follows all rules above. Creative: section 8.9. Adventure: a block breaks only if the held item's can-destroy list names it, otherwise nothing happens **(V)**. Spectator: nothing breaks.
- **Data-driven tools.** Items that redefine their own mining rules are outside this spec; they feed section 3's tool inputs and change nothing else.

## Acceptance tests

### 11.1 Computed vectors

Each row gives the inputs and the result of the reference model: 32-bit float evaluation of sections 5 and 6, with progress added up one tick at a time. All rows assume a correct tool for drops unless marked, the player on the ground with head clear, and no other effects. The last column is exact `ceil(1 / D)`; where it differs from the model, the case is the one flagged under test T5.

| Case | Hardness | Speed | D | Result | ceil(1/D) |
| --- | --- | --- | --- | --- | --- |
| Torch, bare hand | 0 | 1 | unbounded | instant |  |
| Stone, bare hand (no drop) | 1.5 | 1 | 0.0066667 | 151 ticks | 150 |
| Stone, wooden pickaxe | 1.5 | 2 | 0.0444444 | 23 ticks | 23 |
| Stone, diamond pickaxe | 1.5 | 8 | 0.1777778 | 6 ticks | 6 |
| Stone, wooden pickaxe, Eff I | 1.5 | 4 | 0.0888889 | 12 ticks | 12 |
| Stone, diamond pickaxe, Eff V | 1.5 | 34 | 0.7555555 | 2 ticks | 2 |
| Stone, diamond pickaxe, Eff V, Haste I | 1.5 | 40.8 | 0.9066668 | 2 ticks | 2 |
| Stone, diamond pickaxe, Eff V, Haste II | 1.5 | 47.6 | 1.0577778 | instant |  |
| Terracotta, diamond pickaxe, Eff V | 1.25 | 34 | 0.9066667 | 2 ticks | 2 |
| Terracotta, diamond pickaxe, Eff V, Haste I | 1.25 | 40.8 | 1.0880001 | instant |  |
| Packed mud, stone pickaxe, Eff V | 1 | 30 | 1.0000000 | instant |  |
| Packed mud, wooden pickaxe, Eff V | 1 | 28 | 0.9333333 | 2 ticks | 2 |
| Pumpkin, golden axe, Eff V | 1 | 38 | 1.2666667 | instant |  |
| Dirt, diamond shovel | 0.5 | 8 | 0.5333334 | 2 ticks | 2 |
| Dirt, diamond shovel, Eff III | 0.5 | 18 | 1.2000000 | instant |  |
| Snow layer, stone shovel | 0.1 | 4 | 1.3333333 | instant |  |
| Snow layer, wooden shovel | 0.1 | 2 | 0.6666667 | 2 ticks | 2 |
| Leaves, iron hoe | 0.2 | 6 | 1.0000000 | instant |  |
| Leaves, wooden hoe | 0.2 | 2 | 0.3333333 | 3 ticks | 3 |
| Leaves, shears | 0.2 | 15 | 2.5000000 | instant |  |
| Wool, shears | 0.8 | 5 | 0.2083333 | 5 ticks | 5 |
| Wool, shears, Eff V | 0.8 | 31 | 1.2916666 | instant |  |
| Cobweb, sword | 4 | 15 | 0.1250000 | 8 ticks | 8 |
| Obsidian, diamond pickaxe | 50 | 8 | 0.0053333 | 188 ticks | 188 |
| Obsidian, diamond pickaxe, Eff V, Haste II | 50 | 47.6 | 0.0317333 | 32 ticks | 32 |
| Stone, diamond, Eff V, Haste II, airborne | 1.5 | 9.52 | 0.2115555 | 5 ticks | 5 |
| Stone, diamond, Eff V, Haste II, head submerged | 1.5 | 9.52 | 0.2115555 | 5 ticks | 5 |
| Stone, diamond, Eff V, Haste II, Fatigue I | 1.5 | 14.28 | 0.3173333 | 4 ticks | 4 |
| Stone, diamond pickaxe, Fatigue III | 1.5 | 0.0216 | 0.0004800 | 2084 ticks | 2084 |
| Torch, Fatigue III, airborne, submerged | 0 | 0.000108 | unbounded | instant |  |

Float edge cases, where the model says not instant although the exact value is 1: hardness 0.6 with speed 18 (D = 0.99999994) and hardness 0.3 with speed 9 (D = 0.99999994).

### 11.2 In-game tests

Time each test by frame-counting a 60 frames per second recording or with a tick counter, accepting an error of 1 tick.

| Id | Setup | Expected under this spec | If it differs |
| --- | --- | --- | --- |
| T1 | Diamond shovel, Efficiency III, break gravel (hardness 0.6, speed 18) | Not instant, 2 ticks | Instant: the comparison is exact or 64-bit; fix 8.5 |
| T2 | Diamond pickaxe, Efficiency V, Haste II; hold attack across a straight line of 20 stone blocks | About 20 ticks in total | About 120 ticks: instant breaks also wait for the Cooldown; fix 8.4 |
| T3 | Plain diamond pickaxe; hold attack across 5 stone blocks | 6 ticks per block plus 6 ticks between blocks | A different gap: fix the Cooldown in section 7 |
| T4 | Efficiency V, Haste II diamond pickaxe; instantly break 50 stone, then 50 tall grass | Pickaxe loses 50 durability for the stone and 0 for the grass | Loss on grass, or none on stone: fix section 7 rule 6 |
| T5 | Break stone by bare hand; break a cactus by hand | 151 ticks and 13 ticks (float sum) | 150 and 12: replace the running sum with `ceil(1 / D)` in section 6 |
| T6 | While breaking obsidian, drink a Haste potion | The rate rises on the next tick; progress is kept | Progress resets: fix section 7 rule 3 |
| T7 | Break bamboo with a wooden sword, then with an iron axe | Instant with the sword; axe takes its formula time | Sword not instant: fix section 10 |
| T8 | Break obsidian slowly and watch the cracks | 10 images, the first after progress reaches 0.1 | A different count: fix section 7 rule 5 |

## Open points and sources

### 12.1 Rules tagged (V) and what settles them

- **Float evaluation of the instant test** (8.5): T1.
- **Running float sum versus exact ceiling** (6): T5.
- **Instant breaks skip the Cooldown and run one per tick** (8.4): T2. The public instant-mining page states this, but not how it interacts with a Cooldown already running.
- **Exact Cooldown count** (7, rule 4): T3.
- **Tool wear on instant breaks of hardness above 0** (7, rule 6): T4.
- **Item change resets progress; mid-break effect changes keep progress** (7, rule 3): T6.
- **Crack stage formula and hit-sound rhythm** (7, rule 5): T8; the sound rhythm has no test and is low impact.
- **Bamboo with a sword** (10): T7.
- **Sword and shears speed on ordinary blocks.** The public pages give 1.5 for swords and 2 for shears on all blocks. I believe a sword is 1.5 only on plants, leaves, melon and pumpkin (1 elsewhere) and shears are 1 outside their named blocks. Test: break dirt (hardness 0.5) with a sword and with shears. Speed 1 takes 15 ticks, 1.5 takes 10, 2 takes 8.
- **Efficiency on shears and swords.** A bug report says Efficiency does not speed up cobweb with shears; it was closed as not reproducible. Unresolved.
- **Creative hold delay of 6 ticks** (8.9) and **adventure-mode can-destroy rule** (10).
- **Server tolerance of 0.7 and the server progress estimate** (9): not testable without a modified client; implement as optional.
- **Optional multipliers** in section 3: neutral by default; ignore unless a modded environment needs them.

### 12.2 Discrepancies in the public pages

The instant-mining page lists the speed 47.6 under Haste I, but its own formula, and its Haste III row of 54.4, give Haste II for 47.6 and 1.2 for Haste I. This spec follows the formula. The pages also give a few break times that differ from `ceil(1 / D)` by a small amount; the vectors above use the formula as the pages state it.

### 12.3 Companion data

Per-block hardness, tool class, minimum tier and break times for every tool tier are in the data file `minecraft_mining_data.json`, which now carries an `instant` flag on each cell. 54 of its entries carry `check: true` where I was unsure of the tool or tier.

### 12.4 Sources

Pages I opened (Minecraft Wiki snapshot of November 2025, via a mirror):

- [Breaking](https://wiki.ronlab.site/content/minecraftwiki_en_all_maxi_2025-11/Breaking): formula, divisor, modifiers, delay, hardness table.
- [Instant mining](https://wiki.ronlab.site/content/minecraftwiki_en_all_maxi_2025-11/Instant_mined): definition and worked examples.
- [Shears](https://wiki.ronlab.site/content/minecraftwiki_en_all_maxi_2025-11/Shears) and [Sword](https://wiki.ronlab.site/content/minecraftwiki_en_all_maxi_2025-11/Sword): tool speeds.

Seen only as search results, not opened: a bug report on bamboo and sword tool definitions ([MC-269662](https://bugs.mojang.com/browse/MC-269662)), one on Efficiency and shears ([MC-262708](https://bugs.mojang.com/browse/MC-262708)), and an older copy of the Breaking page's tool speed table.
