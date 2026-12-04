# Cleanroom specification: lava and fire damage to the player

Dec 2, 2026 · @Asger

## 1. Scope and provenance

This document describes how fire and lava hurt the player in Minecraft: Java Edition, as a player can observe it, in terms that do not depend on any programming language or engine.

- **Roles.** This is the output of Gary, the describer in a cleanroom split. Robert, the implementer, builds from this document alone.
- **In scope.** Contact with fire, soul fire and lava, the burning that follows, what ends it, and what protects against it.
- **Out of scope.** How fire spreads and how lava flows, damage to other creatures and to items, heat from attacks such as fireballs and lightning, and the general rules of armour.
- **Inputs consulted.** The public wiki pages on Fire, Lava and Damage. No game code was read for this document. The jar subset supplied earlier holds no code for the player.
- **Tags.** Every rule that the consulted pages do not state is tagged **(V)**: verify in the running game. Section 7 gives the tests.

## 2. Terms

| Term | Meaning |
| --- | --- |
| Tick | The world's fixed time step: 1/20 of a second. |
| Point | One unit of health. The player has 20. One heart on screen is 2 points. |
| Contact | The player's body overlaps a cell of fire, soul fire or lava. |
| Hit | One application of damage. |
| Immunity window | The 10 ticks after a hit, during which further hits of the same or lesser size are ignored. |
| Burn timer | A count of ticks carried by the player. While it is above zero, the player is burning. |
| Burning | Being on fire after contact: flames on the body, and one hit per second. |
| Fire Resistance | A temporary effect on the player, from a potion or similar. |
| Fire Protection | An enchantment on armour, in levels I to IV. |

## 3. State

Two numbers on the player decide everything in this document.

- **Burn timer.** Zero or below when the player is not burning. Contact raises it, and it falls by 1 each tick while above zero.
- **Immunity window.** Starts at 10 ticks on every hit that lands and counts down. While it runs, a new hit lands only if it is larger than the hit that started the window, and then only the difference is taken. **(V)** for the rule about larger hits.

The immunity window is why sources that try to hit on every tick, as all three here do, in effect hit twice per second.

## 4. Sources of heat

Fire costs 2 points per second, soul fire 4, and lava 8. All three try to hit on every tick of contact, and the immunity window lets one hit through every 10 ticks.

| Source | Size of a hit | Points per second | Effect on the burn timer |
| --- | --- | --- | --- |
| Fire | 1 | 2 | Set to 160 ticks, which is 8 seconds, once contact has lasted 20 ticks without a break. **(V)** |
| Soul fire | 2 | 4 | As fire. **(V)** |
| Lava | 4 | 8 | Set to 300 ticks, which is 15 seconds, on every tick of contact. |

- **Brushing fire.** A player who passes through fire in under a second takes the contact hits and does not go on burning. **(V)**
- **Lava is instant.** One tick in lava is enough to burn for the full 15 seconds.
- **Lava slows.** In lava the player moves at half speed sideways and at four fifths speed up and down. This matters here only because it lengthens the contact.

Two relatives, for completeness and both **(V)**: a magma block hits for 1 twice per second while the player stands on it without sneaking, and a campfire hits for 1, a soul campfire for 2. Neither starts burning.

## 5. Burning

A burning player loses 1 point per second until the burn timer runs out or something puts him out.

- **Hits.** While the burn timer is above zero it falls by 1 each tick, and the player takes a hit of 1 each time it reaches a multiple of 20. **(V)** for the exact tick.
- **After lava.** A timer of 300 gives 14 hits over just under 15 seconds.
- **After fire.** A timer of 160 gives 7 hits over just under 8 seconds. **(V)**
- **During contact.** While the player is still in fire or lava, the burning hit of 1 falls inside the immunity window of the larger contact hits and adds nothing.
- **Armour.** Burning hits ignore armour.
- **Put out.** Touching water, standing in rain, entering powder snow or stepping into a cauldron of water sets the burn timer to zero at once.
- **Lava wins.** Water does not help while the player is still in lava. Lava sets the timer again on the next tick and keeps hitting.
- **Seen.** Flames show on the burning player, and across his own view.

Informative: on the Peaceful difficulty the player regains health as fast as burning takes it, so burning alone cannot kill him there.

## 6. Protection

One effect cancels heat damage outright, and armour and enchantments reduce it.

| Protection | Fire and soul fire hits | Lava hits | Burning hits |
| --- | --- | --- | --- |
| Fire Resistance | Cancelled | Cancelled | Cancelled |
| Armour, by the game's ordinary armour rule | Reduced **(V)** | Reduced | Not reduced |
| Fire Protection enchantment | Reduced | Reduced | Reduced |
| Protection enchantment | Reduced | Reduced | Reduced |
| Creative and spectator modes | Cancelled **(V)** | Cancelled **(V)** | Cancelled **(V)** |

- **Enchantments.** Each level of Fire Protection on a piece of armour removes 8% of a heat hit, and each level of Protection removes 4%. The pieces add up, to at most 80%. **(V)** for the per-level figures. The cap agrees with the public statement that two pieces of Fire Protection IV and one of Protection IV reach the point where lava can be survived indefinitely.
- **Shorter burning.** Fire Protection also shortens the burn timer, by 15% per level of the best piece worn. **(V)**
- **Order.** Armour is applied to a hit first, then the enchantments. **(V)**
- **Difficulty.** The difficulty setting does not change the size of heat hits. **(V)**
- **Armour wears.** Armour that reduces a hit loses durability by it.

## 7. Acceptance tests

Each test uses a player with 20 points, no armour and natural healing switched off, unless it says otherwise. Run in the real game, the same tests settle the **(V)** rules.

| Id | Setup | Expected |
| --- | --- | --- |
| H1 | Stand in fire for 5 seconds. | 10 hits of 1, at ticks 0, 10, 20 and so on. 10 points remain. |
| H2 | Stand in soul fire. | Hits of 2 every 10 ticks. Dead on the tenth hit, at tick 90. |
| H3 | Stand in lava. | Hits of 4 every 10 ticks. Dead on the fifth hit, at tick 40. With ordinary healing, public documentation gives 2.5 seconds. |
| H4 | Touch lava for one tick, then stand on dry ground. | One hit of 4, then 14 hits of 1 over just under 15 seconds. 2 points remain. |
| H5 | Run through one cell of fire in under a second. | One or two hits of 1. No burning afterwards. |
| H6 | Stand in fire for 2 seconds, then step out. | Contact hits while inside, then 7 hits of 1 over just under 8 seconds. |
| H7 | Burn after lava, then step into water. Repeat with rain, powder snow and a water cauldron. | Burning ends on the tick of contact in every case. |
| H8 | Stand in lava that has water falling onto the player. | Hits of 4 continue at the same rate. |
| H9 | Repeat H1 to H4 with Fire Resistance. | No health is lost in any of them. |
| H10 | Repeat H4 in a full set of diamond armour. | The lava hit is smaller than 4. Each burning hit is still 1. |
| H11 | Stand in lava with two pieces of Fire Protection IV and one of Protection IV. | Each hit is reduced to a fifth before armour, and the player with ordinary healing survives indefinitely. |
| H12 | Stand in a cell that holds both fire and the edge of lava. | 4 points are lost per 10 ticks, not 5. |

## 8. Open points and sources

Seven points rest on the author's unverified knowledge and not on the consulted pages.

| No. | Open point | Where | Settled by |
| --- | --- | --- | --- |
| 1 | A larger hit inside the immunity window lands for the difference. | 3 | H12 |
| 2 | Fire needs 20 ticks of unbroken contact before burning starts, and then sets 160 ticks. | 4 | H5, H6 |
| 3 | The exact ticks on which burning hits fall. | 5 | H4, counted tick by tick |
| 4 | Armour reduces fire contact hits as it does lava hits. | 6 | H1 in armour |
| 5 | The per-level figures of the enchantments, the order of armour and enchantments, and the 15% shorter burning. | 6 | H11 and variants |
| 6 | Creative and spectator modes take no heat damage, and difficulty does not scale it. | 6 | Direct trial |
| 7 | The figures for magma blocks and campfires. | 4 | Direct trial |

These points can also be closed from the game's code, as was done for water. The classes for the player and for damage were not in the jar subset.

### Sources

All three pages were read in a November 2025 snapshot of the Minecraft Wiki. Each is long, and only its first part was read.

- [Fire](https://wiki.ronlab.site/content/minecraftwiki_en_all_maxi_2025-11/Fire): hit sizes for fire and soul fire, burning at 1 point per second, what puts it out.
- [Lava](https://wiki.ronlab.site/content/minecraftwiki_en_all_maxi_2025-11/Lava): hits of 4, the timer of 300 ticks and its 14 hits, Fire Resistance, the enchantment threshold, movement in lava.
- [Damage](https://wiki.ronlab.site/content/minecraftwiki_en_all_maxi_2025-11/Damage): which hits armour and enchantments reduce.
