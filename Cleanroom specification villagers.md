# Cleanroom specification: villagers

26 Dec 2026 · @Asger

## 1. Scope and provenance

This document describes how villagers live, work, trade and react to danger in Minecraft: Java Edition 26.4.1, in terms that do not depend on any programming language or engine.

- **Roles.** This is the output of Gary, the describer in a cleanroom split. Robert, the implementer, builds from this document alone. Robert must not consult the game’s code, its data files, mods or third-party reimplementations.
- **Version described.** Java Edition 26.4.1, released 17 December 2026. Bedrock Edition differs in several rules and is not described.
- **In scope.** State, claimed places, professions, schedule, food, farming, breeding, reputation, trading, every trade table, the experimental trade rebalance, danger, zombie conversion and curing.
- **Out of scope.** Wandering traders, village generation, raid waves, zombie sieges, cats, the game’s own pathfinding, sounds, particles, models and textures.
- **Inputs consulted.** The game’s published data files for 26.4.1 (trades, trade pools, schedule, chest loot, gifts, item and enchantment lists), and the public wiki pages listed in section 15.
- **Status of the rules.** Every trade, price, pool, schedule time and chest chance was read from the data files. Behaviour that lives in the game’s code was taken from the wiki. The tag (V) means: not confirmed by either source, verify in the running game.
- **Wording.** “Must” marks behaviour required for a match. “Informative” marks context that Robert may ignore.

Sections 3 to 15 describe the game. Section 16 does not: it is a design for better behaviour, and it applies only while its switch is on.

## 2. Switches

The implementation must offer three world settings. The second decides whether a jungle master librarian sells Unbreaking III or Unbreaking II, and the third makes villagers move and react sensibly.

| Switch | Values | Default | Effect |
| --- | --- | --- | --- |
| Trade rebalance | on, off | on | On: librarians, armorers and five kinds of chest follow section 12. Off: section 11 applies everywhere. |
| Reduced master books | on, off | off | Only read while the rebalance is on. Off: the special book of a master librarian has the enchantment’s highest level. On: it has the lower level the game’s own experiment uses. |
| Smarter villagers | on, off | on | On: section 16 applies on top of the other sections and wins where they differ. Off: villagers behave as the game’s own do. |

- With the rebalance on and reduced master books on, trades match the game’s own experiment exactly.
- The second and third switches are additions made for this specification. The game has no such settings.
- All defaults are choices made for this specification. In the game the experiment is off unless the player enables it.
- Offers are drawn once and then stored with the villager (10.1). Flipping a trade switch must not alter offers that already exist. It affects only offers drawn afterwards.

## 3. Terms

Every term below is used with exactly this meaning in the rest of the document.

| Term | Meaning |
| --- | --- |
| Cell | One unit cube of the world grid. Distances are in cells. |
| Tick | The world’s fixed time step: 1/20 of a second. |
| Day | 24,000 ticks, which is 20 minutes. Tick 0 is 06:00 on the game’s clock. |
| Biome type | One of seven regional kinds a villager belongs to for life: desert, jungle, plains, savanna, snow, swamp, taiga. |
| Profession | One of thirteen jobs, or none, or nitwit. |
| Unemployed | Has no profession but can take one. |
| Nitwit | Can never take a profession. |
| Career level | 1 to 5: Novice, Apprentice, Journeyman, Expert, Master. |
| Villager experience | The number that decides the career level. Separate from the player’s experience. |
| Claimed place | A bed, job site or gathering site that a villager holds. See section 5. |
| Job site | The object that belongs to one profession, such as a lectern for a librarian. |
| Gathering site | A bell that villagers meet at. |
| Offer | One concrete trade a villager has: what it wants, what it gives, and its counters. |
| Pool | The list of possible offers for one profession at one career level. |
| Uses | How many times an offer can be taken before it locks. |
| Restock | The event that sets the taken count of every offer back to zero. |
| Demand | A stored number per offer that raises its price after heavy buying. |
| Multiplier | A fixed number per offer, 0.05 or 0.2, that scales demand and reputation into emeralds. |
| Reputation | What one villager thinks of one player. See section 9. |
| Treasure enchantment | Here: Mending, Frost Walker, Curse of Binding, Curse of Vanishing. Their books cost double. |
| Common book, special book | The two kinds of enchanted book under the rebalance. See 12.1. |

## 4. State

A villager is a creature with 20 health points that remembers a job, its places, its offers and its opinion of every player it has dealt with.

### 4.1 What is stored

- Biome type, profession, career level and villager experience.
- Age. A child becomes an adult 24,000 ticks after birth.
- Food points, and a hidden inventory of 8 slots that starts empty.
- At most one bed, one job site and one gathering site, plus one provisional job site (5.2).
- Its offers, each with a taken count and a demand value.
- The number of recent restocks and the time of the last one.
- Reputation entries, per player and per kind.
- When it last slept, and when it last noticed an iron golem.

All of this must survive saving and loading. Villagers never vanish because players are far away.

### 4.2 Body

| Property | Adult | Child |
| --- | --- | --- |
| Health points | 20 | 20 |
| Height | 1.95 | 0.98 |
| Width | 0.6 | 0.49 |

- Villagers open and close wooden and copper doors. They cannot use iron doors, trapdoors or fence gates.
- A villager that dies drops nothing of its own, and its inventory is lost.
- Villagers never attack.

### 4.3 Biome type

The biome type is fixed at creation and never changes, wherever the villager is taken.

| Created by | Biome type |
| --- | --- |
| Spawning | The type of the biome at that position. |
| Birth | 50%: the biome at the place of birth. 25%: the first parent’s type. 25%: the second parent’s type. |
| Zombie conversion and curing | Kept from before. |

| Biome type | Biomes |
| --- | --- |
| Desert | Desert, badlands, eroded badlands, wooded badlands |
| Jungle | Jungle, bamboo jungle, sparse jungle |
| Savanna | Savanna, savanna plateau, windswept savanna |
| Snow | Snowy plains, snowy taiga, snowy slopes, snowy beach, ice spikes, grove, jagged peaks, frozen peaks, frozen river, frozen ocean, deep frozen ocean, cold ocean |
| Swamp | Swamp, mangrove swamp |
| Taiga | Taiga, old growth pine taiga, old growth spruce taiga, windswept hills, windswept forest, windswept gravelly hills |
| Plains | Every other biome |

Informative: no village generates in a jungle or a swamp. A player gets those two types by breeding villagers there, or by curing a zombie villager that spawned there. This matters for section 12.

## 5. Claimed places

A villager looks for a bed, a job site and a gathering site within 48 cells, and holds at most one of each.

### 5.1 Kinds

| Place | Object | Villagers per place | Who claims it |
| --- | --- | --- | --- |
| Bed | Any bed | 1 | Everyone, children included |
| Job site | See section 6 | 1 | Unemployed adults, and employed ones that lost theirs |
| Gathering site | Bell | 32 (V) | Everyone |

### 5.2 Taking a job site

1. The villager picks the nearest free job site inside a sphere of radius 48.
2. It claims the site provisionally. Nobody else can claim it from that moment.
3. It walks there. If it has not arrived after 1,200 ticks (60 seconds), it drops the provisional claim and may try again at once.
4. When it stands within 2 cells of the site’s centre, the claim becomes full, and an unemployed villager takes the matching profession.

An employed villager whose job site is gone looks only for sites of its own profession. An unemployed villager with a provisional claim gives it up to a nearby villager of the matching profession that has no site (V).

### 5.3 Beds and gathering sites

- A bed is claimed only if the villager can find a path to it.
- A bed counts for breeding (8.4) only if the two cells above it are empty.
- A villager keeps its gathering site. A newer or closer bell does not pull it away.

### 5.4 Losing a place

- If the object is destroyed, its owner loses the claim. The owner notices once it is within 16 cells of the spot (V).
- If the owner repeatedly fails to reach the place for 1,200 ticks, the claim is released (V).
- When a villager dies or becomes a zombie villager, all its claims are released.
- An owner that finds a stranger sleeping in its bed gives up that bed (V).

### 5.5 What counts as a village

The world is divided into sections of 16 by 16 by 16 cells. A section holding at least one claimed place is a village centre. That section and the 26 around it are village. There is no stored village object, population figure or fixed centre.

A villager that finds itself outside a village walks back toward one.

## 6. Professions and career levels

The job site decides the profession, and the first trade makes the profession permanent.

### 6.1 Professions

| Profession | Job site |
| --- | --- |
| Armorer | Blast furnace |
| Butcher | Smoker |
| Cartographer | Cartography table |
| Cleric | Brewing stand |
| Farmer | Composter |
| Fisherman | Barrel |
| Fletcher | Fletching table |
| Leatherworker | Cauldron, empty or filled |
| Librarian | Lectern |
| Mason | Stonecutter |
| Shepherd | Loom |
| Toolsmith | Smithing table |
| Weaponsmith | Grindstone |

### 6.2 Gaining and losing a profession

- Only unemployed adults gain a profession. Children and nitwits never do.
- A villager that has never traded and loses its job site becomes unemployed again. It may then take any free job site.
- When such a villager takes a job again, its offers are drawn anew. Informative: this is why players break and replace a lectern until the wanted book appears.
- A villager that has traded at least once keeps its profession, level and offers for good, even without a job site. Without a job site it cannot restock.

### 6.3 Career levels

Each completed trade adds the offer’s experience value to the villager experience. The level follows from the total.

| Level | Name | Total needed | Offers added |
| --- | --- | --- | --- |
| 1 | Novice | 0 | 2 |
| 2 | Apprentice | 10 | 2 |
| 3 | Journeyman | 70 | 2 |
| 4 | Expert | 150 | 2 |
| 5 | Master | 250 | 2, librarian 3 |

- The level rises by one at a time, 40 ticks after the trading screen closes (V).
- On each rise the villager gets Regeneration I for 200 ticks, and new offers are added below the old ones. Old offers stay.
- A Master keeps giving the player experience, but gains no further level.

## 7. Daily schedule

The time of day alone selects a villager’s activity, with one timetable for adults and one for children.

| From tick | Game clock | Adults | Children |
| --- | --- | --- | --- |
| 10 | 06:00 | Wander | Wander |
| 2,000 | 08:00 | Work | Wander |
| 3,000 | 09:00 | Work | Play |
| 6,000 | 12:00 | Work | Wander |
| 9,000 | 15:00 | Gather | Wander |
| 10,000 | 16:00 | Gather | Play |
| 11,000 | 17:00 | Wander | Play |
| 12,000 | 18:00 | Rest | Rest |

Panic, a rung bell and a raid override the timetable. See section 13. When they end, the villager resumes whatever the clock says.

- **Wander.** Walk around the village, look at others, talk, share food, breed.
- **Work.** Stay near the job site and visit it repeatedly. The villager works when the site is one of the eight cells around its feet, or one of the nine cells in the layer directly under them. Unemployed villagers and nitwits wander instead.
- **Gather.** Walk to the gathering site, stand around it and talk. Villagers without one wander.
- **Play.** Children chase each other and jump on beds.
- **Rest.** Walk to the own bed and sleep. A villager without a bed waits inside a house until morning.

A sleeping villager wakes when the rest period ends, and also when any of these happens:

- a bell rings
- it is hurt
- it is pushed off the bed
- its bed is destroyed or used by someone else
- food is thrown to it

After waking early it does not lie down again for 100 ticks (V).

## 8. Food, farming and breeding

Two adults with 12 food points each and one free bed within 48 cells produce one child.

### 8.1 Picking up items

A villager picks up these items within 4 cells and puts them in its inventory, if there is room:

- bread, wheat, beetroots, carrots and potatoes
- wheat seeds, beetroot seeds, torchflower seeds and pitcher pods
- bone meal, farmers only

If the world setting that lets creatures change the world is off, villagers neither pick up items nor harvest.

### 8.2 Farming

Only farmers farm, and only during work.

- A farmer looks for farmland within 4 cells sideways and 2 cells up or down (V), and acts on cells it stands next to.
- It harvests fully grown wheat, carrots, potatoes and beetroots. The drops fall on the ground and are picked up as in 8.1.
- It plants on empty farmland, using any of these from its inventory: wheat seeds, beetroot seeds, carrots, potatoes, torchflower seeds, pitcher pods.
- It uses bone meal from its inventory on crops that are not fully grown.
- At the composter it turns 3 wheat into 1 bread, as long as it holds 36 bread or fewer (V). It composts surplus wheat seeds and beetroot seeds, keeping 10 of each (V), and takes the bone meal.

### 8.3 Food points and sharing

| Item | Food points |
| --- | --- |
| Bread | 4 |
| Carrot, potato, beetroot | 1 |

- The food in the inventory counts together with points left over from earlier meals.
- When two villagers talk, one gives food if it is a farmer or holds at least 24 points, and the other holds fewer than 12.
- It throws half of one stack if the stack is more than half full. Otherwise it throws whatever exceeds 24 items. It never empties a slot.
- A farmer also throws wheat to other farmers once it holds more than half a stack (V: whether only farmers receive it).

### 8.4 Breeding

Both partners must meet all of these conditions:

- adult, and not asleep
- at least 12 food points
- at least 6,000 ticks since the last birth it took part in
- currently in the wander activity (V), so employed villagers do not breed during work hours

The sequence:

1. The two face each other and stay together for 275 to 324 ticks (V), showing hearts.
2. Both eat until they have 12 points, and both lose 12 points. This happens even if the next step fails.
3. The game looks for an unclaimed bed within 48 cells that can be reached and has two empty cells above it.
4. With no such bed, both show angry particles and no child is born.
5. With such a bed, a child appears, the bed is claimed for it (V), and both parents wait 6,000 ticks before they can breed again.

The child has no profession. Its biome type follows 4.3. There is no other population limit.

### 8.5 Growing up

A child becomes an adult after 24,000 ticks. It is then unemployed and may claim a job site.

## 9. Reputation and gifts

Each villager keeps five separate counters per player, and their weighted sum is the reputation that moves prices.

### 9.1 The five kinds

| Kind | Caused by | Gain | Maximum | Loss per day | Loss when shared | Weight |
| --- | --- | --- | --- | --- | --- | --- |
| Lasting gratitude | Curing this villager | 20 | 20 | 0 | never shared | 5 |
| Gratitude | Curing this villager | 25 | 25 | 1 | 5 | 1 |
| Business | Each completed trade | 2 | 25 | 2 | 20 | 1 |
| Anger | Hitting this villager | 25 | 200 | 20 | 20 | -1 |
| Horror | Killing another villager within its sight | 25 | 100 | 10 | 10 | -5 |

- Reputation = the sum of counter times weight. It lies between -700 and +150.
- One cure gives 20 × 5 + 25 = 125 at once, and 100 of that never fades.
- Curing the same villager again adds nothing lasting. It can at most refill faded gratitude to 25 (V).
- One witnessed killing gives -125.
- Horror reaches villagers that see the victim die, inside a box extending 16 cells from it. The killer must be a player the villagers can identify.
- Daily loss is applied once per 24,000 ticks. A counter below 2 is removed (V).

### 9.2 Sharing

Villagers pass opinions on when they talk, during the wander and gather activities.

- A villager takes part in at most one exchange per 1,200 ticks (V).
- Each receives up to 10 randomly chosen entries from the other (V).
- A received counter is first lowered by the loss in the table. The villager then keeps the larger of its own value and the received one (V).

### 9.3 Iron golems

An iron golem that no player built attacks a player whose reputation is -100 or lower with any villager near the golem. Near means within 10 cells sideways and 8 cells up or down.

### 9.4 Gifts for a hero

A player with the Hero of the Village effect gets gifts from villagers nearby. Each villager waits 600 to 6,600 ticks between gifts and throws one when the player is within 5 cells (V). One entry of its list is chosen with equal chance.

| Villager | Gift |
| --- | --- |
| Armorer | One piece of chainmail armour |
| Butcher | Cooked rabbit, chicken, porkchop, beef or mutton |
| Cartographer | Map, paper |
| Cleric | Redstone, lapis lazuli |
| Farmer | Bread, pumpkin pie, cookie |
| Fisherman | Cod, salmon |
| Fletcher | Arrow 26 in 39. Otherwise 0 or 1 tipped arrow of one of 13 basic effects |
| Leatherworker | Leather |
| Librarian | Book |
| Mason | Clay |
| Shepherd | Wool of any of the 16 colours |
| Toolsmith | Stone pickaxe, axe, hoe or shovel |
| Weaponsmith | Stone axe, golden axe, iron axe |
| Unemployed, nitwit | Wheat seeds |
| Child | Poppy |

## 10. Trading rules

A villager’s offers are drawn once per career level, kept for good, and priced per player at the moment the trading screen opens.

### 10.1 Drawing offers

- When a villager reaches a level, take the pool for its profession and level. Remove every entry whose biome condition the villager fails.
- Draw 2 different entries, each equally likely. For a Master librarian draw 3.
- If the pool has no more entries than that, take them all.
- Random parts of an offer (10.2) are rolled now and never again.
- Offers of a Novice are drawn when it takes its profession or when first needed. The difference is not observable.
- Children, nitwits, unemployed and sleeping villagers do not trade. A villager serves one player at a time (V).

### 10.2 Random parts

| Symbol or item | Rule |
| --- | --- |
| E, enchanted gear | E is a whole number from 5 to 19, all equally likely. The item is enchanted as an enchanting table of power E would do it, without treasure enchantments. E is also added to the price. The total never exceeds 64. |
| B, enchanted book | Pick one of the listed enchantments, all equally likely. Pick its level L from 1 to its highest, all equally likely. Price = 2 + 3 × L + a whole number from 0 to 4 + 10 × L. Double it for a treasure enchantment. Cap it at 64. |
| Dyed leather | Mix 1, 2 or 3 random dyes, with chances 1/16, 6/16 and 9/16. |
| Suspicious stew | One effect, all equally likely: night vision 5 s, jump boost 8 s, weakness 7 s, blindness 6 s, poison 14 s, saturation 7 s. |
| Tipped arrows | One of the 43 brewable effect potions, all equally likely. Longer and stronger versions count separately. |
| Maps | Points to the nearest matching structure not yet explored, searched within 100 chunks (V: unit, and what happens if none is found). |

Book prices that follow from rule B:

| Level | Ordinary | Treasure |
| --- | --- | --- |
| I | 5 to 19 | 10 to 38 |
| II | 8 to 32 | 16 to 64 |
| III | 11 to 45 | not sold |
| IV | 14 to 58 | not sold |
| V | 17 to 64 | not sold |

### 10.3 Price shown to a player

Only the first wanted item changes price. The second wanted item and the given item never change.

```latex
P = \min\Bigl(S,\ \max\bigl(1,\ p + \max(0,\lfloor p\,m\,D \rfloor) - \lfloor m\,R \rfloor - H\bigr)\Bigr)
```

| Symbol | Meaning |
| --- | --- |
| P | Price shown |
| S | Largest stack of the wanted item: 64 for emeralds, 1 for a lava bucket |
| p | Base price of the offer |
| m | Multiplier, 0.05 or 0.2 |
| D | Demand (10.5) |
| R | Reputation (9.1). Rounding is downward, so -0.5 becomes -1 |
| H | 0 without Hero of the Village. With the effect at level h: p × (0.3 + 0.0625 × (h - 1)), rounded down, but at least 1 |

### 10.4 Completing a trade

1. The wanted items are consumed and the given items are handed over.
2. The taken count rises by 1. When it equals the uses, the offer locks until the next restock.
3. The villager gains the offer’s experience value, and business reputation rises by 2.
4. The player gets 3 to 6 experience, plus 5 if this trade makes the villager rise a level.

### 10.5 Restocking and demand

A villager restocks at its job site, at most twice a day.

At each restock, for every offer with uses U and taken count T, in this order:

1. Demand becomes D + 2 × T - U. More than half sold raises it, less than half sold lowers it. It may go below zero.
2. The taken count becomes 0.

When a restock happens (V for every number except the limit of two):

- It needs at least one offer with a taken count above 0.
- The first restock of a period is always allowed. The second needs 2,400 ticks since the first. A third is refused.
- A new period begins 12,000 ticks after the last restock, or when a new day has begun.
- When a period begins and the old one had fewer than two restocks, the missing ones are made up. All taken counts become 0 first, then demand falls by U for each missing restock.
- A new villager therefore soon reaches a demand of -2 × U. Informative: this is why the first two sold-out rounds do not raise the price.

## 11. Standard trade tables

These tables are complete, and each row is one pool entry unless the row says “per colour”. Uses, experience (XP) and multiplier (Mult) are as defined in sections 3 and 10. E and B are explained in 10.2. “Any biome” applies unless a row or a note names a biome type.

With the rebalance on, 12.1 replaces the librarian table and 12.2 replaces the armorer table. All other tables stay.

### 11.1 Armorer

| Level | Wants | Gives | Uses | XP | Mult |
| --- | --- | --- | --- | --- | --- |
| 1 | 15 coal | 1 emerald | 16 | 2 | 0.05 |
| 1 | 7 emeralds | 1 iron leggings | 12 | 1 | 0.2 |
| 1 | 4 emeralds | 1 iron boots | 12 | 1 | 0.2 |
| 1 | 5 emeralds | 1 iron helmet | 12 | 1 | 0.2 |
| 1 | 9 emeralds | 1 iron chestplate | 12 | 1 | 0.2 |
| 2 | 4 iron ingots | 1 emerald | 12 | 10 | 0.05 |
| 2 | 36 emeralds | 1 bell | 12 | 5 | 0.2 |
| 2 | 1 emerald | 1 chainmail boots | 12 | 5 | 0.2 |
| 2 | 3 emeralds | 1 chainmail leggings | 12 | 5 | 0.2 |
| 3 | 1 lava bucket | 1 emerald | 12 | 20 | 0.05 |
| 3 | 1 emerald | 1 chainmail helmet | 12 | 10 | 0.2 |
| 3 | 4 emeralds | 1 chainmail chestplate | 12 | 10 | 0.2 |
| 3 | 5 emeralds | 1 shield | 12 | 10 | 0.2 |
| 3 | 1 diamond | 1 emerald | 12 | 20 | 0.05 |
| 4 | 14 + E emeralds | 1 enchanted diamond leggings | 3 | 15 | 0.2 |
| 4 | 8 + E emeralds | 1 enchanted diamond boots | 3 | 15 | 0.2 |
| 5 | 8 + E emeralds | 1 enchanted diamond helmet | 3 | 30 | 0.2 |
| 5 | 16 + E emeralds | 1 enchanted diamond chestplate | 3 | 30 | 0.2 |

### 11.2 Butcher

| Level | Wants | Gives | Uses | XP | Mult |
| --- | --- | --- | --- | --- | --- |
| 1 | 14 raw chicken | 1 emerald | 16 | 2 | 0.05 |
| 1 | 7 raw porkchops | 1 emerald | 16 | 2 | 0.05 |
| 1 | 4 raw rabbit | 1 emerald | 16 | 2 | 0.05 |
| 1 | 1 emerald | 1 rabbit stew | 12 | 1 | 0.05 |
| 2 | 15 coal | 1 emerald | 16 | 2 | 0.05 |
| 2 | 1 emerald | 5 cooked porkchops | 16 | 5 | 0.05 |
| 2 | 1 emerald | 8 cooked chicken | 16 | 5 | 0.05 |
| 3 | 7 raw mutton | 1 emerald | 16 | 20 | 0.05 |
| 3 | 10 raw beef | 1 emerald | 16 | 20 | 0.05 |
| 4 | 10 dried kelp blocks | 1 emerald | 12 | 30 | 0.05 |
| 5 | 10 sweet berries | 1 emerald | 12 | 30 | 0.05 |

### 11.3 Cartographer

| Level | Wants | Gives | Uses | XP | Mult |
| --- | --- | --- | --- | --- | --- |
| 1 | 24 paper | 1 emerald | 12 | 2 | 0.05 |
| 1 | 7 emeralds | 1 empty map | 12 | 1 | 0.05 |
| 2 | 11 glass panes | 1 emerald | 12 | 10 | 0.05 |
| 2 | 8 emeralds and 1 compass | 1 regional map, one entry per map in the list below | 12 | 5 | 0.2 |
| 3 | 1 compass | 1 emerald | 12 | 20 | 0.05 |
| 3 | 13 emeralds and 1 compass | 1 ocean monument map | 12 | 10 | 0.2 |
| 3 | 12 emeralds and 1 compass | 1 trial chambers map | 12 | 10 | 0.2 |
| 4 | 7 emeralds | 1 item frame | 12 | 15 | 0.05 |
| 4 | 2 emeralds | 1 banner, one entry per colour in the list below | 12 | 15 | 0.05 |
| 5 | 8 emeralds | 1 globe banner pattern | 12 | 30 | 0.05 |
| 5 | 14 emeralds and 1 compass | 1 woodland mansion map | 12 | 30 | 0.2 |

| Biome type | Regional maps at level 2 | Banners at level 4 |
| --- | --- | --- |
| Desert | Savanna village, plains village, jungle temple | Orange, lime, gray, cyan, green |
| Jungle | Swamp hut, savanna village, desert village | Yellow, brown, green |
| Plains | Taiga village, savanna village | White, yellow, pink, brown |
| Savanna | Plains village, desert village, jungle temple | Orange, magenta, green, red |
| Snow | Taiga village, plains village, swamp hut | White, blue, light blue, cyan, red |
| Swamp | Taiga village, snowy village, jungle temple | Light blue, purple, black |
| Taiga | Snowy village, plains village, swamp hut | Blue, lime, pink, purple |

### 11.4 Cleric

| Level | Wants | Gives | Uses | XP | Mult |
| --- | --- | --- | --- | --- | --- |
| 1 | 32 rotten flesh | 1 emerald | 16 | 2 | 0.05 |
| 1 | 1 emerald | 2 redstone | 12 | 1 | 0.05 |
| 2 | 3 gold ingots | 1 emerald | 12 | 10 | 0.05 |
| 2 | 1 emerald | 1 lapis lazuli | 12 | 5 | 0.05 |
| 3 | 2 rabbit’s feet | 1 emerald | 12 | 20 | 0.05 |
| 3 | 4 emeralds | 1 glowstone | 12 | 10 | 0.05 |
| 4 | 4 turtle scutes | 1 emerald | 12 | 30 | 0.05 |
| 4 | 9 glass bottles | 1 emerald | 12 | 30 | 0.05 |
| 4 | 5 emeralds | 1 ender pearl | 12 | 15 | 0.05 |
| 5 | 22 nether wart | 1 emerald | 12 | 30 | 0.05 |
| 5 | 3 emeralds | 1 bottle of enchanting | 12 | 30 | 0.05 |

### 11.5 Farmer

| Level | Wants | Gives | Uses | XP | Mult |
| --- | --- | --- | --- | --- | --- |
| 1 | 20 wheat | 1 emerald | 16 | 2 | 0.05 |
| 1 | 26 potatoes | 1 emerald | 16 | 2 | 0.05 |
| 1 | 22 carrots | 1 emerald | 16 | 2 | 0.05 |
| 1 | 15 beetroots | 1 emerald | 16 | 2 | 0.05 |
| 1 | 1 emerald | 6 bread | 16 | 1 | 0.05 |
| 2 | 6 pumpkins | 1 emerald | 12 | 10 | 0.05 |
| 2 | 1 emerald | 4 pumpkin pies | 12 | 5 | 0.05 |
| 2 | 1 emerald | 4 apples | 16 | 5 | 0.05 |
| 3 | 3 emeralds | 18 cookies | 12 | 10 | 0.05 |
| 3 | 4 melons | 1 emerald | 12 | 20 | 0.05 |
| 4 | 1 emerald | 1 cake | 12 | 15 | 0.05 |
| 4 | 1 emerald | 1 suspicious stew | 12 | 15 | 0.05 |
| 5 | 3 emeralds | 3 golden carrots | 12 | 30 | 0.05 |
| 5 | 4 emeralds | 3 glistering melon slices | 12 | 30 | 0.05 |

### 11.6 Fisherman

| Level | Wants | Gives | Uses | XP | Mult |
| --- | --- | --- | --- | --- | --- |
| 1 | 20 string | 1 emerald | 16 | 2 | 0.05 |
| 1 | 10 coal | 1 emerald | 16 | 2 | 0.05 |
| 1 | 6 raw cod and 1 emerald | 6 cooked cod | 16 | 1 | 0.05 |
| 1 | 3 emeralds | 1 bucket of cod | 16 | 1 | 0.05 |
| 2 | 15 raw cod | 1 emerald | 16 | 10 | 0.05 |
| 2 | 6 raw salmon and 1 emerald | 6 cooked salmon | 16 | 5 | 0.05 |
| 2 | 2 emeralds | 1 campfire | 12 | 5 | 0.05 |
| 3 | 13 raw salmon | 1 emerald | 16 | 20 | 0.05 |
| 3 | 3 + E emeralds | 1 enchanted fishing rod | 3 | 10 | 0.2 |
| 4 | 6 tropical fish | 1 emerald | 12 | 30 | 0.05 |
| 5 | 4 pufferfish | 1 emerald | 12 | 30 | 0.05 |
| 5 | 1 boat, the wood depends on the biome type | 1 emerald | 12 | 30 | 0.05 |

Boat wood: oak for plains, spruce for taiga and snow, jungle for desert and jungle, acacia for savanna, dark oak for swamp.

### 11.7 Fletcher

| Level | Wants | Gives | Uses | XP | Mult |
| --- | --- | --- | --- | --- | --- |
| 1 | 32 sticks | 1 emerald | 16 | 2 | 0.05 |
| 1 | 1 emerald | 16 arrows | 12 | 1 | 0.05 |
| 1 | 10 gravel and 1 emerald | 10 flint | 12 | 1 | 0.05 |
| 2 | 26 flint | 1 emerald | 12 | 10 | 0.05 |
| 2 | 2 emeralds | 1 bow | 12 | 5 | 0.05 |
| 3 | 14 string | 1 emerald | 16 | 20 | 0.05 |
| 3 | 3 emeralds | 1 crossbow | 12 | 10 | 0.05 |
| 4 | 24 feathers | 1 emerald | 16 | 30 | 0.05 |
| 4 | 2 + E emeralds | 1 enchanted bow | 3 | 15 | 0.05 |
| 5 | 8 tripwire hooks | 1 emerald | 12 | 30 | 0.05 |
| 5 | 3 + E emeralds | 1 enchanted crossbow | 3 | 15 | 0.05 |
| 5 | 2 emeralds and 5 arrows | 5 tipped arrows | 12 | 30 | 0.05 |

### 11.8 Leatherworker

All leather items are dyed as in 10.2.

| Level | Wants | Gives | Uses | XP | Mult |
| --- | --- | --- | --- | --- | --- |
| 1 | 6 leather | 1 emerald | 16 | 2 | 0.05 |
| 1 | 3 emeralds | 1 leather leggings | 12 | 1 | 0.2 |
| 1 | 7 emeralds | 1 leather chestplate | 12 | 1 | 0.2 |
| 2 | 26 flint | 1 emerald | 12 | 10 | 0.05 |
| 2 | 5 emeralds | 1 leather helmet | 12 | 5 | 0.2 |
| 2 | 4 emeralds | 1 leather boots | 12 | 5 | 0.2 |
| 3 | 9 rabbit hide | 1 emerald | 12 | 20 | 0.05 |
| 3 | 7 emeralds | 1 leather chestplate | 12 | 1 | 0.2 |
| 4 | 4 turtle scutes | 1 emerald | 12 | 30 | 0.05 |
| 4 | 6 emeralds | 1 leather horse armour | 12 | 15 | 0.2 |
| 5 | 6 emeralds | 1 saddle | 12 | 30 | 0.2 |
| 5 | 5 emeralds | 1 leather helmet | 12 | 5 | 0.2 |

### 11.9 Librarian

| Level | Wants | Gives | Uses | XP | Mult |
| --- | --- | --- | --- | --- | --- |
| 1 | 24 paper | 1 emerald | 16 | 2 | 0.05 |
| 1 | B emeralds and 1 book | 1 enchanted book | 12 | 1 | 0.2 |
| 1 | 9 emeralds | 1 bookshelf | 12 | 1 | 0.05 |
| 2 | 4 books | 1 emerald | 12 | 10 | 0.05 |
| 2 | B emeralds and 1 book | 1 enchanted book | 12 | 5 | 0.2 |
| 2 | 1 emerald | 1 lantern | 12 | 5 | 0.05 |
| 3 | 5 ink sacs | 1 emerald | 12 | 20 | 0.05 |
| 3 | B emeralds and 1 book | 1 enchanted book | 12 | 10 | 0.2 |
| 3 | 1 emerald | 4 glass | 12 | 10 | 0.05 |
| 4 | 2 books and quills | 1 emerald | 12 | 30 | 0.05 |
| 4 | B emeralds and 1 book | 1 enchanted book | 12 | 15 | 0.2 |
| 4 | 5 emeralds | 1 clock | 12 | 15 | 0.05 |
| 4 | 4 emeralds | 1 compass | 12 | 15 | 0.05 |
| 5 | 3 emeralds | 1 yellow candle | 12 | 30 | 0.05 |
| 5 | 3 emeralds | 1 red candle | 12 | 30 | 0.05 |

The standard book pool holds 40 enchantments, whatever the biome type. Highest levels are in brackets.

- **Armour:** Protection (4), Fire Protection (4), Feather Falling (4), Blast Protection (4), Projectile Protection (4), Respiration (3), Aqua Affinity (1), Thorns (3), Depth Strider (3), Frost Walker (2)
- **Melee:** Sharpness (5), Smite (5), Bane of Arthropods (5), Knockback (2), Fire Aspect (2), Looting (3), Sweeping Edge (3), Density (5), Breach (4), Lunge (3)
- **Tools:** Efficiency (5), Silk Touch (1), Fortune (3), Unbreaking (3), Mending (1)
- **Bow and crossbow:** Power (5), Punch (2), Flame (1), Infinity (1), Multishot (1), Quick Charge (3), Piercing (4)
- **Fishing rod and trident:** Luck of the Sea (3), Lure (3), Loyalty (3), Impaling (5), Riptide (3), Channeling (1)
- **Curses:** Curse of Binding (1), Curse of Vanishing (1)

### 11.10 Mason

| Level | Wants | Gives | Uses | XP | Mult |
| --- | --- | --- | --- | --- | --- |
| 1 | 10 clay balls | 1 emerald | 16 | 2 | 0.05 |
| 1 | 1 emerald | 10 bricks | 16 | 1 | 0.05 |
| 2 | 20 stone | 1 emerald | 16 | 10 | 0.05 |
| 2 | 1 emerald | 4 chiseled stone bricks | 16 | 5 | 0.05 |
| 3 | 16 granite | 1 emerald | 16 | 20 | 0.05 |
| 3 | 16 andesite | 1 emerald | 16 | 20 | 0.05 |
| 3 | 16 diorite | 1 emerald | 16 | 20 | 0.05 |
| 3 | 1 emerald | 4 dripstone blocks | 16 | 10 | 0.05 |
| 3 | 1 emerald | 4 polished andesite | 16 | 10 | 0.05 |
| 3 | 1 emerald | 4 polished diorite | 16 | 10 | 0.05 |
| 3 | 1 emerald | 4 polished granite | 16 | 10 | 0.05 |
| 4 | 12 nether quartz | 1 emerald | 12 | 30 | 0.05 |
| 4 | 1 emerald | 1 dyed terracotta, per colour (16 entries) | 12 | 15 | 0.05 |
| 4 | 1 emerald | 1 glazed terracotta, per colour (16 entries) | 12 | 15 | 0.05 |
| 5 | 1 emerald | 1 quartz pillar | 12 | 30 | 0.05 |
| 5 | 1 emerald | 1 block of quartz | 12 | 30 | 0.05 |

### 11.11 Shepherd

| Level | Wants | Gives | Uses | XP | Mult |
| --- | --- | --- | --- | --- | --- |
| 1 | 18 wool, per colour: white, brown, gray, black | 1 emerald | 16 | 2 | 0.05 |
| 1 | 2 emeralds | 1 shears | 12 | 1 | 0.05 |
| 2 | 12 dye, per colour: white, gray, black, light blue, lime | 1 emerald | 16 | 10 | 0.05 |
| 2 | 1 emerald | 1 wool, per colour (16 entries) | 16 | 5 | 0.05 |
| 2 | 1 emerald | 4 carpets, per colour (16 entries) | 16 | 5 | 0.05 |
| 3 | 12 dye, per colour: yellow, light gray, orange, red, pink | 1 emerald | 16 | 20 | 0.05 |
| 3 | 3 emeralds | 1 bed, per colour (16 entries) | 12 | 10 | 0.05 |
| 4 | 12 dye, per colour: brown, purple, blue, green, magenta, cyan | 1 emerald | 16 | 30 | 0.05 |
| 4 | 3 emeralds | 1 banner, per colour (16 entries) | 12 | 15 | 0.05 |
| 5 | 2 emeralds | 3 paintings | 12 | 30 | 0.05 |

### 11.12 Toolsmith

| Level | Wants | Gives | Uses | XP | Mult |
| --- | --- | --- | --- | --- | --- |
| 1 | 15 coal | 1 emerald | 16 | 2 | 0.05 |
| 1 | 1 emerald | 1 stone axe | 12 | 1 | 0.2 |
| 1 | 1 emerald | 1 stone shovel | 12 | 1 | 0.2 |
| 1 | 1 emerald | 1 stone pickaxe | 12 | 1 | 0.2 |
| 1 | 1 emerald | 1 stone hoe | 12 | 1 | 0.2 |
| 2 | 4 iron ingots | 1 emerald | 12 | 10 | 0.05 |
| 2 | 36 emeralds | 1 bell | 12 | 5 | 0.2 |
| 3 | 30 flint | 1 emerald | 12 | 20 | 0.05 |
| 3 | 1 + E emeralds | 1 enchanted iron axe | 3 | 10 | 0.2 |
| 3 | 2 + E emeralds | 1 enchanted iron shovel | 3 | 10 | 0.2 |
| 3 | 3 + E emeralds | 1 enchanted iron pickaxe | 3 | 10 | 0.2 |
| 3 | 4 emeralds | 1 diamond hoe | 3 | 10 | 0.2 |
| 4 | 12 + E emeralds | 1 enchanted diamond axe | 3 | 15 | 0.2 |
| 4 | 5 + E emeralds | 1 enchanted diamond shovel | 3 | 15 | 0.2 |
| 4 | 1 diamond | 1 emerald | 12 | 30 | 0.05 |
| 5 | 13 + E emeralds | 1 enchanted diamond pickaxe | 3 | 30 | 0.2 |

### 11.13 Weaponsmith

| Level | Wants | Gives | Uses | XP | Mult |
| --- | --- | --- | --- | --- | --- |
| 1 | 15 coal | 1 emerald | 16 | 2 | 0.05 |
| 1 | 3 emeralds | 1 iron axe | 12 | 1 | 0.2 |
| 1 | 2 + E emeralds | 1 enchanted iron sword | 3 | 1 | 0.2 |
| 2 | 4 iron ingots | 1 emerald | 12 | 10 | 0.05 |
| 2 | 36 emeralds | 1 bell | 12 | 5 | 0.2 |
| 3 | 24 flint | 1 emerald | 12 | 20 | 0.05 |
| 4 | 12 + E emeralds | 1 enchanted diamond axe | 3 | 15 | 0.2 |
| 4 | 1 diamond | 1 emerald | 12 | 30 | 0.05 |
| 5 | 8 + E emeralds | 1 enchanted diamond sword | 3 | 30 | 0.2 |

## 12. The trade rebalance

With the rebalance on, the biome type decides which books a librarian and which armour an armorer can offer, and a Master librarian always sells one special book.

### 12.1 Librarian

| Level | Wants | Gives | Uses | XP | Mult |
| --- | --- | --- | --- | --- | --- |
| 1 | 24 paper | 1 emerald | 16 | 2 | 0.05 |
| 1 | 9 emeralds | 1 bookshelf | 12 | 1 | 0.05 |
| 1 | B emeralds and 1 book | 1 common book | 12 | 1 | 0.2 |
| 2 | 4 books | 1 emerald | 12 | 10 | 0.05 |
| 2 | 1 emerald | 1 lantern | 12 | 5 | 0.05 |
| 2 | B emeralds and 1 book | 1 common book | 12 | 5 | 0.2 |
| 3 | 5 ink sacs | 1 emerald | 12 | 20 | 0.05 |
| 3 | 1 emerald | 4 glass | 12 | 10 | 0.05 |
| 3 | B emeralds and 1 book | 1 common book | 12 | 10 | 0.2 |
| 4 | 2 books and quills | 1 emerald | 12 | 30 | 0.05 |
| 4 | 5 emeralds | 1 clock | 12 | 15 | 0.05 |
| 4 | 4 emeralds | 1 compass | 12 | 15 | 0.05 |
| 5 | 3 emeralds | 1 yellow candle | 12 | 30 | 0.05 |
| 5 | 3 emeralds | 1 red candle | 12 | 30 | 0.05 |
| 5 | S emeralds and 1 book | 1 special book | 12 | 30 | 0.2 |

- Two of three entries are drawn at levels 1 to 4, so each of the levels 1, 2 and 3 offers a common book with chance 2/3.
- All three entries are taken at level 5. The special book is certain.

**Common books.** Pick one of the three enchantments of the librarian’s biome type, then a level and price by rule B in 10.2. The highest level is possible. The switch for reduced books does not touch common books.

| Biome type | Common enchantments (highest level) |
| --- | --- |
| Desert | Fire Protection (4), Thorns (3), Infinity (1) |
| Jungle | Feather Falling (4), Projectile Protection (4), Power (5) |
| Plains | Punch (2), Smite (5), Bane of Arthropods (5) |
| Savanna | Knockback (2), Curse of Binding (1), Sweeping Edge (3) |
| Snow | Aqua Affinity (1), Looting (3), Frost Walker (2) |
| Swamp | Depth Strider (3), Respiration (3), Curse of Vanishing (1) |
| Taiga | Blast Protection (4), Fire Aspect (2), Flame (1) |

**Special books.** The switch “reduced master books” chooses the column. Prices are in emeralds.

| Biome type | Switch off: full level | Price S | Switch on: reduced level | Price S |
| --- | --- | --- | --- | --- |
| Jungle | Unbreaking III | 11 to 46 | Unbreaking II | 8 to 33 |
| Taiga | Fortune III | 11 to 46 | Fortune II | 8 to 33 |
| Plains | Protection IV | 14 to 59 | Protection III | 11 to 46 |
| Savanna | Sharpness V | 17 to 64 | Sharpness III | 11 to 46 |
| Desert | Efficiency V | 17 to 64 | Efficiency III | 11 to 46 |
| Snow | Silk Touch I | 5 to 19 | Silk Touch I | 5 to 19 |
| Swamp | Mending I | 10 to 38 | Mending I | 10 to 38 |

- For the first five rows, S = 2 + 3 × L + a whole number from 0 to 5 + 10 × L, all equally likely, capped at 64. L is the book’s level.
- The reduced prices are the game’s. The full-level prices are this specification’s extension: they put the full level into the same formula.
- For Silk Touch and Mending, S follows rule B, so Mending is doubled as a treasure enchantment.
- A higher special level is the only difference the switch makes.

### 12.2 Armorer

| Level | Biome types | Wants | Gives | Uses | XP | Mult |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | All | 15 coal | 1 emerald | 16 | 2 | 0.05 |
| 1 | All but jungle, swamp | 5 iron ingots | 1 emerald | 12 | 5 | 0.05 |
| 2 | All but jungle, swamp | 4 emeralds | 1 iron boots | 12 | 5 | 0.05 |
| 2 | All but jungle, swamp | 5 emeralds | 1 iron helmet | 12 | 5 | 0.05 |
| 2 | All but jungle, swamp | 7 emeralds | 1 iron leggings | 12 | 5 | 0.05 |
| 2 | All but jungle, swamp | 9 emeralds | 1 iron chestplate | 12 | 5 | 0.05 |
| 2 | Jungle, swamp | 4 emeralds | 1 chainmail boots | 12 | 5 | 0.05 |
| 2 | Jungle, swamp | 5 emeralds | 1 chainmail helmet | 12 | 5 | 0.05 |
| 2 | Jungle, swamp | 7 emeralds | 1 chainmail leggings | 12 | 5 | 0.05 |
| 2 | Jungle, swamp | 9 emeralds | 1 chainmail chestplate | 12 | 5 | 0.05 |
| 3 | All | 1 lava bucket | 1 emerald | 12 | 20 | 0.05 |
| 3 | All | 5 emeralds | 1 shield | 12 | 10 | 0.2 |
| 3 | All | 36 emeralds | 1 bell | 12 | 10 | 0.2 |

A jungle or swamp Novice therefore has one offer, not two.

**Expert (level 4).** Every row has 3 uses, 15 XP and multiplier 0.05. Prices are in emeralds, one pool entry per piece. Two entries are drawn.

| Biome type | Material and enchantment | Boots | Helmet | Leggings | Chestplate |
| --- | --- | --- | --- | --- | --- |
| Desert | Iron, Thorns I | 8 | 9 | 11 | 13 |
| Plains | Iron, Protection I | 8 | 9 | 11 | 13 |
| Savanna | Iron, Curse of Binding | 2 | 3 | 5 | 7 |
| Snow | Iron, Frost Walker I on boots, Aqua Affinity on helmet | 8 | 9 | none | none |
| Jungle | Chainmail, Unbreaking I | 8 | 9 | 11 | 13 |
| Swamp | Chainmail, Mending | 8 | 9 | 11 | 13 |

The taiga Expert swaps one plain diamond piece for another. It accepts pieces of any wear.

| Wants | Gives |
| --- | --- |
| 4 emeralds and 1 diamond boots | 1 diamond leggings |
| 4 emeralds and 1 diamond leggings | 1 diamond chestplate |
| 4 emeralds and 1 diamond helmet | 1 diamond boots |
| 2 emeralds and 1 diamond chestplate | 1 diamond helmet |

**Master (level 5).** Every row has 30 XP and multiplier 0.05. Two entries are drawn from the rows of the biome type.

| Biome type | Wants | Gives | Uses |
| --- | --- | --- | --- |
| Desert | 16 emeralds and 4 diamonds | 1 diamond chestplate, Thorns I | 3 |
| Desert | 16 emeralds and 3 diamonds | 1 diamond leggings, Thorns I | 3 |
| Plains | 16 emeralds and 3 diamonds | 1 diamond leggings, Protection I | 3 |
| Plains | 12 emeralds and 2 diamonds | 1 diamond boots, Protection I | 3 |
| Savanna | 6 emeralds and 2 diamonds | 1 diamond helmet, Curse of Binding | 3 |
| Savanna | 8 emeralds and 3 diamonds | 1 diamond chestplate, Curse of Binding | 3 |
| Snow | 12 emeralds and 2 diamonds | 1 diamond boots, Frost Walker I | 3 |
| Snow | 12 emeralds and 3 diamonds | 1 diamond helmet, Aqua Affinity | 3 |
| Jungle | 9 emeralds | 1 chainmail helmet, Projectile Protection I | 3 |
| Jungle | 8 emeralds | 1 chainmail boots, Feather Falling I | 3 |
| Swamp | 9 emeralds | 1 chainmail helmet, Respiration I | 3 |
| Swamp | 8 emeralds | 1 chainmail boots, Depth Strider I | 3 |
| Taiga | 18 emeralds and 4 diamonds | 1 diamond chestplate, Blast Protection I | 3 |
| Taiga | 18 emeralds and 3 diamonds | 1 diamond leggings, Blast Protection I | 3 |
| Taiga | 1 block of diamond | 42 emeralds | 12 |
| All but taiga | 1 block of iron | 4 emeralds | 12 |

### 12.3 Chests

Five kinds of chest get one extra chance at a book, so the enchantments remain obtainable by exploring. The book’s level is random from 1 to the highest, all equally likely.

| Chest | Extra book | Chance per chest |
| --- | --- | --- |
| Abandoned mineshaft | Efficiency | 1/5 |
| Desert pyramid | Unbreaking | 2/7 |
| Jungle temple | Unbreaking | 1/2 |
| Pillager outpost | Quick Charge | 2/3 |
| Ancient city | Mending | 1/20 |

- In the desert pyramid and the ancient city, the book shares its draw with the armour trim template. It takes its chance from the “nothing” result, and the template keeps its own.
- In the desert pyramid, the ordinary random enchanted book also falls from weight 20 of 247 to 10 of 237 per main draw.
- Informative: the game’s rebalance chests also hold a saddle where the standard ones hold leather. This looks like an oversight in the data, so Robert may ignore it.

### 12.4 Other reductions that stay

The switch covers book levels only. These parts also make trading weaker than standard, and they belong to the rebalance itself:

- Twelve enchantments are not sold at all: Lure, Luck of the Sea, Loyalty, Impaling, Riptide, Channeling, Multishot, Quick Charge, Piercing, Density, Breach, Lunge.
- Experts sell no books.
- Diamond armour costs diamonds as well as emeralds, and carries one fixed level I enchantment instead of a random set.
- Armour offers use multiplier 0.05 instead of 0.2. A cured armorer’s discount on them is a quarter of the standard one.
- Armorers no longer buy single diamonds.

## 13. Danger

Villagers never fight. They flee, call an iron golem if enough of them agree, and may turn into zombie villagers.

### 13.1 Panic

A villager panics when it is hurt, or when it can see a hostile creature within that creature’s distance:

| Creature | Distance |
| --- | --- |
| Zombie, husk, drowned, zombie villager, vex | 8 |
| Vindicator, zoglin | 10 |
| Evoker, illusioner, ravager | 12 |
| Pillager | 15 |

- Seeing needs an unobstructed line between the eyes of the two.
- Panic replaces every other activity. The villager runs away from the threat at 1.5 times its walking speed (V).
- Panic ends when no listed creature is close and visible and the villager is no longer being hurt. The timetable then resumes.

### 13.2 Bell and raid

- When a bell rings, villagers that hear it stop what they do and hide in a house, preferably their own. They come out after about 15 seconds if no raid is on (V).
- During a raid, villagers hide in houses. One of them rings the bell before the first wave if it can.
- A bell rung during a raid outlines every raider within 48 cells for 60 ticks.

### 13.3 Calling an iron golem

A villager tries to call a golem each time it exchanges opinions with another (9.2), and every 100 ticks while it panics. The call succeeds only if enough villagers within 10 cells qualify, the caller included.

| Trigger | Qualifying villagers needed |
| --- | --- |
| Exchanging opinions | 5 |
| Panicking | 3 |

A villager qualifies when all of these hold:

- it slept within the last 24,000 ticks
- it has not noticed an iron golem in the last 600 ticks. It looks for one within 16 cells every 200 ticks
- it was not within 10 cells of a successful call in the last 600 ticks

The golem appears near the caller:

1. Try up to 10 random spots, at most 8 cells away sideways and 6 up or down.
2. A spot works if its floor can carry the golem, the two cells above the floor are free and not water, and no creature is in the way.
3. If no spot works, nothing happens and the villagers may try again.

### 13.4 Becoming a zombie villager

A villager killed by a zombie, husk, drowned, frostbite, zombie villager or zombified piglin may turn into a zombie villager instead of dying.

| Difficulty | Chance |
| --- | --- |
| Easy | 0% |
| Normal | 50% |
| Hard | 100% |

The zombie villager keeps biome type, profession, offers and whether it is a child. It also keeps level, experience and reputation (V). The inventory and all claimed places are lost.

### 13.5 Curing

1. The zombie villager must have the Weakness effect. A player then uses a golden apple on it.
2. Weakness ends at once, and Strength begins and lasts until the cure completes.
3. A countdown starts at a random value from 3,600 to 6,000 ticks and falls by 1 per tick.
4. Each tick there is a 1% chance to speed up. The game then looks for iron bars and bed halves in the 9 by 9 by 9 cells around it, and counts at most 14. Each one has a 30% chance to take off one more tick.
5. At zero, the zombie villager becomes a villager again with everything it kept, and has Nausea for 200 ticks.
6. The player who used the apple gains the two gratitude entries of 9.1.
7. Worn and held items drop, except those with Curse of Binding.

A cured villager that had traded before keeps its profession and offers. One that never traded loses its profession unless it finds a matching job site.

### 13.6 Lightning

A villager struck by lightning becomes a witch, child or adult. The witch is full size and never vanishes because players are far away.

## 14. Acceptance tests

An implementation matches when all of these scenarios give the stated result. Unless a test says otherwise, demand and reputation are 0 and no hero effect is active.

### 14.1 Life and work

| # | Setup | Expected |
| --- | --- | --- |
| 1 | Unemployed adult, free lectern 10 cells away, clear path | It walks there, becomes a librarian and has 2 offers |
| 2 | That librarian has never traded. Break the lectern, then place a new one | It becomes unemployed, then a librarian with newly drawn offers |
| 3 | As 2, but after one trade | Profession and offers unchanged throughout |
| 4 | Two adults with 3 bread each, three beds, two of them claimed | One child. Both parents have 0 food points |
| 5 | As 4, without the third bed | Angry particles, no child, and the bread is still gone |
| 6 | An employed villager watched for a full day | Job site from tick 2,000, bell from 9,000, bed from 12,000 |
| 7 | Five villagers that slept, no golem within 16 cells, talking at the bell | An iron golem appears |
| 8 | As 7, with an iron golem in view | No new golem |
| 9 | A zombie kills a villager, 20 times on Easy and 20 times on Hard | 0 and 20 zombie villagers |
| 10 | Cure with no iron bars or beds near | Done after 3,600 to 6,000 ticks |

### 14.2 Prices

| # | Base price p | Multiplier m | Condition | Price shown |
| --- | --- | --- | --- | --- |
| 11 | 32 | 0.05 | Just cured, R = 125 | 26 |
| 12 | 30 | 0.2 | Just cured, R = 125 | 5 |
| 13 | 30 | 0.2 | Cured long ago, R = 100 | 10 |
| 14 | 30 | 0.2 | Hit once, R = -25 | 35 |
| 15 | 30 | 0.2 | Saw one killing, R = -125 | 55 |
| 16 | 30 | 0.2 | Hero of the Village I | 21 |
| 17 | 30 | 0.2 | Hero of the Village V | 14 |
| 18 | 1 | 0.05 | Hero of the Village I | 1 |
| 19 | 9 | 0.05 | Demand 12 | 14 |

Test 20: an offer with 12 uses and demand 0 is restocked. Demand becomes 12 after 12 trades, 0 after 6 trades, and -12 after 0 trades.

### 14.3 The switches

| # | Rebalance | Reduced master books | Setup | Expected |
| --- | --- | --- | --- | --- |
| 21 | on | off | Jungle librarian reaches Master | Yellow candle, red candle, and Unbreaking III for 11 to 46 emeralds and 1 book |
| 22 | on | on | Jungle librarian reaches Master | Yellow candle, red candle, and Unbreaking II for 8 to 33 emeralds and 1 book |
| 23 | on | off | Jungle librarian is moved to a desert, then reaches Master | Unbreaking III, not Efficiency |
| 24 | on | off, then on | A Master already sells Unbreaking III | The offer does not change |
| 25 | on | either | Swamp librarian reaches Master | Mending for 10 to 38 emeralds and 1 book |
| 26 | on | off | Many desert librarians reach Master | Efficiency V, never above 64 emeralds, exactly 64 in about 16% of cases |
| 27 | on | either | Many plains Novice librarians | About 2 in 3 sell a book, always Punch, Smite or Bane of Arthropods |
| 28 | on | either | Snow armorer reaches Expert | Both offers: iron boots with Frost Walker I, iron helmet with Aqua Affinity |
| 29 | off | not read | Any librarian reaches Master | Yellow candle and red candle only |

## 15. Open points and sources

### 15.1 Where the sources disagree

- **Business reputation per trade.** The wiki gives 4 in one table and 2 in another on the same page. This document uses 2.
- **Demand.** The wiki counts purchases twice and subtracts the remaining uses, which gives 3 × T - U. This document uses 2 × T - U (V). Test with an offer sold exactly half out: under this document its price does not move.
- **Special book prices.** The data gives a range of 0 to 35 for level III. Read as inclusive, the highest price is 46, one more than rule B allows. The wiki lists 45 (V).
- **Farmer drops.** The wiki says a killed farmer can drop bone meal. The game’s own loot list for villagers is empty, and this document follows it.

### 15.2 Still unverified

The tag (V) marks timings and ranges that live only in the game’s compiled code. The ones that matter most are the restock timing (10.5), the opinion exchange (9.2) and the farmland search (8.2). A subset of the game’s jar with the villager classes would settle them.

### 15.3 Not covered

Wandering traders are left out. Their improved trades were once part of the rebalance experiment, but have been standard since 1.21.5, so no switch affects them.

### 15.4 Sources

- [Game data files for 26.4.1](https://github.com/misode/mcmeta/tree/26.4.1-data), a public copy: trades, pools, schedule, chest loot, gifts, enchantment lists
- Minecraft Wiki, read 26 December 2026: [Villager](https://minecraft.wiki/w/Villager), [Trading](https://minecraft.wiki/w/Trading), [Villager Trade Rebalance](https://minecraft.wiki/w/Villager_Trade_Rebalance), [Zombie Villager](https://minecraft.wiki/w/Zombie_Villager), [Iron Golem](https://minecraft.wiki/w/Iron_Golem), [Village mechanics](https://minecraft.wiki/w/Village_mechanics), [Wandering Trader](https://minecraft.wiki/w/Wandering_Trader)

## 16. Smarter villagers

With this switch on, a villager never walks into a place it cannot walk out of, and it no longer gives up, piles up or runs toward danger.

This section is a design, not a description of the game. It overrides sections 5, 7 and 13 where they differ. It answers complaints that players repeat: villagers [stuck on the way to beds and job sites](https://feedback.minecraft.net/hc/en-us/community/posts/39274961673997-Improve-Villager-AI), [staring up at a bed on the next floor all night, or walking off cliffs](https://feedback.minecraft.net/hc/en-us/community/posts/360077336471-Villager-AI-Update), [blocked by a neighbour’s bed](https://feedback.minecraft.net/hc/en-us/community/posts/360076992451-Make-Villagers-smarter), and [caught behind doors](https://bugs.mojang.com/browse/MC-278842).

All numbers in this section are starting values and may be tuned. The rules must hold whatever the numbers are.

### 16.1 Terms

| Term | Meaning |
| --- | --- |
| Route | A chain of cells the villager can follow by its own movement: walking, swimming, climbing up 1 cell, dropping, opening a door, or climbing as in 16.4. |
| Route length | The number of cells along the route. In this section every distance to a goal is a route length, never a straight line through walls. |
| One-way step | A step the villager cannot walk back up: a drop of 2 or 3 cells. |
| Anchor | A claimed place the villager can reach right now. If it can reach none, its anchor is the cell it stands in. |
| Trap | A cell from which the villager could no longer reach every anchor it has now. |
| No-stop cell | A cell to pass through but never to stand still in. See 16.3. |
| Shelter | A roofed cell from which every way out is closed by walls or closed doors, checked over at most 512 cells. |

### 16.2 Holes and drops

Why the game’s villagers get stuck: they accept drops of up to 3 cells but can climb only 1. Every hole 2 or 3 cells deep is therefore a trap they walk into willingly.

1. A drop of 1 cell is an ordinary step.
2. A drop of 2 or 3 cells is allowed only if the landing cell is not a trap. The villager checks this before it takes the step.
3. A drop of 4 cells or more is never taken.
4. A forbidden step counts as a wall. The villager plans around it. If no other route exists, the goal is unreachable.
5. An open trapdoor counts as the hole it uncovers. A closed trapdoor counts as floor.
6. These rules hold in every activity, wandering and fleeing included. One exception: a villager with a threat within 3 cells and no other way out may drop up to 3 cells into a trap.

The anchor rule also covers villagers a player has penned in. Their pen is their anchor, so they neither try to escape nor drop deeper.

### 16.3 Dangerous and awkward cells

| Cell | Rule |
| --- | --- |
| Lava, fire, lit campfire, magma block, cactus, sweet berry bush, wither rose, powder snow | Never entered, and never touched in passing. |
| Any cell beside lava | Used only if no other route exists. |
| Portals of any kind | Never entered. |
| Water deeper than 1 cell | Avoided while a dry route of up to twice the length exists. A villager in the water swims to the nearest bank it can climb. |
| Farmland | Walked on, never jumped or dropped onto. A villager must never trample a crop. |
| Cobweb | Avoided while any other route exists. |

**No-stop cells.** A villager without a goal must not stand still in any of these. If it finds itself in one, it moves to the nearest ordinary cell.

- a doorway, and the cells directly in front of and behind it
- stairs, ladders, scaffolding and rails
- the top of a bed, unless it is going to sleep, and the top of any furniture or flower pot
- a cell beside a trap or beside a drop of 4 cells or more. Informative: this keeps passers-by from nudging it over the edge

### 16.4 Doors, ladders and stairs

- A door is judged by whether the passage is free in its present state. If the door blocks the way when “open”, because it was placed sideways, the villager toggles it the other way.
- Whoever opens a door closes it within 10 ticks after leaving the doorway. It waits up to 40 ticks if another villager is about to follow.
- A villager does not open a door while a creature from 13.1 is visible within 8 cells of it, unless the villager is outside and fleeing in.
- Upper floors are ordinary goals. A route may use any number of stairs and floors.
- Villagers climb ladders and scaffolding, up and down, but only to reach a claimed place, to flee, or to leave a trap. They never do so while wandering. Without this limit, villagers in a cellar would stroll out through the player’s own ladder.

### 16.5 Getting unstuck

1. Every 40 ticks, a walking villager compares the route length left with the last check. If it has not shrunk twice in a row, the villager is stuck.
2. A stuck villager treats the cell that blocks it as closed for 200 ticks and plans a new route.
3. After three failed plans in a row it sets the goal aside for 600 ticks and does something else. It must not keep pushing against the obstacle.
4. The end of a route is a cell from which the goal can be used, such as a cell beside the bed. The villager never settles for the nearest point on the wrong side of a wall or floor.

**Accidents.** A villager can still end up in a trap, for example when it is pushed or washed into one. If it could reach a claimed place within the last 1,200 ticks and now cannot reach any, it shows a visible sign above its head every 100 ticks. The sign stops when it can reach one again, or after 24,000 ticks. A player can then help by placing one block. A villager that was carried off by boat or minecart never shows the sign.

A villager never breaks or places blocks to free itself, and it is never teleported.

### 16.6 Crowds

- Two villagers never have the same destination cell. At the bell, each picks its own free cell within 8 cells of the bell, at least 2 cells from the next villager.
- A walking villager stops at another creature instead of pressing into it.
- If a standing or sleeping villager blocks the way, the route goes around it. If there is no way around, a standing villager steps aside.
- When two villagers meet head-on in a passage one cell wide, the one with the shorter way back to a wider spot backs up. On a tie, the one that entered later backs up.

### 16.7 Beds and job sites

- **Nearest means nearest to walk.** This replaces the straight-line choice in 5.2. A place is claimed only if a route leads there and back.
- A provisional claim is dropped as soon as the route is lost and no new one is found, instead of after 1,200 ticks.
- **The player’s choice counts.** When a player places a bed or job site, villagers within 4 cells that could use it have the first claim for 100 ticks, nearest first.
- **Swapping beds.** At tick 11,000, two villagers of the same village swap beds if that shortens their two walks between bed and job site by at least 8 cells in total.
- **No bed in reach at night.** A villager that cannot reach its own bed claims another free bed it can reach. If there is none, it goes to the nearest shelter. It does not stand under its bed and look up.
- **Restocking first.** During work, a villager with a locked offer and a restock left (10.5) goes to its job site before anything else.

### 16.8 Night, storms and fleeing

- A villager sets out early enough to be in bed at tick 12,000, but not before tick 11,000.
- Between tick 12,000 and the next morning it does not leave its shelter unless the shelter is no longer safe.
- In a thunderstorm every villager goes to a shelter and stays there. Informative: lightning turns villagers into witches (13.6).

**Fleeing.** This replaces “runs away from the threat” in 13.1. A villager picks the first option below that exists, and reconsiders every 20 ticks.

1. The nearest shelter whose whole route stays at least 4 cells from every visible threat.
2. The nearest iron golem, under the same condition.
3. The cell within 16 cells that lies farthest from all threats and has at least two ways out.
4. If none of these exists, any step that increases the distance.

It closes the door behind it and stays inside until it has seen no threat for 200 ticks.

**Warning others.** A villager that sees a threat warns every villager within 16 cells that can see it. The warned ones flee too. They do not count toward the three panicking villagers of 13.3, so golems appear no more often than before.

### 16.9 Trading manners

- When a player within 4 cells looks at a villager and holds something it wants, the villager stops and faces him for up to 200 ticks.
- A villager does not start walking while its trading screen is open.
- Danger overrides both rules.

### 16.10 What does not change

- Trades, prices, restock limits, breeding conditions, reputation and the number of golems.
- Fences, fence gates, trapdoors and iron doors hold villagers exactly as before.
- The rules govern only the villager’s own steps. Players, pistons, water, boats and minecarts can still move it anywhere, holes and portals included.

> ⚠️ Machines that rely on a villager stepping into a hole by itself stop working. The common case is a breeder whose children walk onto open trapdoors and fall into a collector. Water or a piston can move them instead, or the switch can be turned off.

### 16.11 Limits on computing cost

| Search | Limit |
| --- | --- |
| Planning a route | Once per 20 ticks per villager, sooner only when a new threat appears. At most 4,096 cells, spread over several ticks if needed |
| Checking whether a drop leads into a trap | At most 512 cells. If the limit is reached without an answer, the drop counts as a trap |
| Remembering that answer | 1,200 ticks, or until a block changes in the section of 16 by 16 by 16 cells that holds the landing cell |
| All villagers together | At most 16 searches per tick. The rest wait in line, those in danger first |

A villager that waits for its turn keeps following its old route if that is still safe. Otherwise it stands still.

### 16.12 Acceptance tests

Section 14 also holds with this switch on, with one difference. In test 6 the walk to bed may begin up to 1,000 ticks earlier.

| # | Setup | Expected |
| --- | --- | --- |
| S1 | A field with twenty open pits, each 1 cell wide and 3 deep, and ten villagers for five days | No villager enters a pit |
| S2 | A pit 3 deep with a staircase leading out of it back to the village | Villagers may drop in, and they walk out again |
| S3 | A villager is pushed into a closed pit | It shows the sign. One block placed as a step lets it out, and the sign stops |
| S4 | An open trapdoor over a shaft, on the shortest way to the bell | The villager walks around it |
| S5 | A bed on the third floor, reached by stairs behind a door | The villager sleeps in it every night |
| S6 | A bed directly behind an outer wall, with the door on the far side of the house | The villager uses the door and never waits at the wall |
| S7 | A row of beds with one sleeper in the way and a free path around it | The second villager walks around and goes to bed |
| S8 | A door placed sideways, so that it blocks the way when open | The villager gets through |
| S9 | Two villagers head-on in a corridor 1 cell wide and 10 long | Both reach their goals within 400 ticks |
| S10 | Twenty villagers gathering at a bell beside a cliff 10 cells high, for five days | None falls |
| S11 | A lectern placed 2 cells from one unemployed villager, while another stands 10 cells away | The near one becomes the librarian |
| S12 | A zombie between a villager and its house, with a second house behind the villager | It runs to the second house, not past the zombie |
| S13 | Ripe wheat across the shortest way to the bell, for five days | No farmland is trampled by a villager |
| S14 | A trading hall: a villager in a cell of 1 by 1 with its job site | It trades and restocks as in section 10, and never shows the sign |
| S15 | A cellar with villagers, their beds, job sites and bell, and a ladder up to the surface | No villager climbs out |
| S16 | A villager is pushed off a bridge into a river | It swims to the nearest bank it can climb and walks home |
