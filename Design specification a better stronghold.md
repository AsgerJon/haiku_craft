# Design specification: a better stronghold

Dec 2, 2026 · @Asger

## 1. Scope and intent

This document specifies a replacement for the Minecraft stronghold: the same role in the game, a new design, written so that it can be built in any engine with a grid of cubic cells.

- **Kept.** The role: the stronghold is the way to the one portal to the final dimension, and that portal asks for twelve eyes of ender. Section 5 states it.
- **Set by the owner, first round.** An entrance that is obvious from the surface and from the air, a compass made in a ritual of twelve eyes, and a single descending series of escalating challenges, each with a staging hall of beds and provisions before it and a reward after it.
- **Set by the owner, second round.** The ritual uses up its eyes. Kit gear vanishes on death, and kit armour is capped below the top grade and cannot be worked. Three layers of unbreakable material surround the stronghold. The End portal moves to a sanctuary on the Nether roof, reached through a lit Nether portal that the last champion's fall reveals. In this first version all strongholds are identical; biome-specific versions come later.
- **Invented here.** How sections 6 to 14 carry that direction out. None of it comes from the game's code or from any existing mod.
- **Driven by complaints.** Section 2 collects what players say is wrong with the vanilla stronghold. Section 3 turns each complaint into a goal with a test.
- **Mostly engine-neutral.** Materials, creatures and mechanics are named by their job, with a fallback where a mechanic may be missing. Section 13 is the exception: it speaks of the Nether and its roof, which another engine must translate.
- **Reader.** Robert, the implementer. He needs no knowledge of the vanilla stronghold beyond section 5.

The vanilla stronghold has been essentially the same structure since release 1.0, so no version distinction is made.

## 2. What players say is wrong

Players make nine recurring complaints, and they agree with each other to a striking degree. The sample is Mojang's public feedback site plus two articles, read on the date above. It is a reading of opinion, not a survey.

| Id | Complaint | In short | Voiced in |
| --- | --- | --- | --- |
| C1 | Aimless maze | Endless narrow tunnels and spiral staircases, dead ends into rock, rooms and corridors that exist only to hide the portal. | [Stronghold revamp](https://feedback.minecraft.net/hc/en-us/community/posts/360049252991-Stronghold-revamp), [Beebom guide](https://beebom.com/minecraft-strongholds) |
| C2 | Cramped, not grand | Rooms and tunnels are small. Nothing feels ominous or majestic. | [Stronghold revamp](https://feedback.minecraft.net/hc/en-us/community/posts/360049252991-Stronghold-revamp), [structures thread](https://feedback.minecraft.net/hc/en-us/community/posts/360009230852?page=3) |
| C3 | No threat | No guardian, no traps, a few silverfish. Reaching the portal is no accomplishment. | [Update stronghold](https://feedback.minecraft.net/hc/en-us/community/posts/38707369767693-Update-stronghold-PLEASE), [Stronghold boss](https://feedback.minecraft.net/hc/en-us/community/posts/46093912016781-Stronghold-Boss), [comment](https://feedback.minecraft.net/hc/en-us/community/posts/4411459361805/comments/4411512170765), [Bigger and more dangerous](https://feedback.minecraft.net/hc/en-us/community/posts/17803351109901-Better-Bigger-and-More-Dangerous-Dungeons) |
| C4 | Poor loot | The chests are weak for so rare a place. Only the library is worth the walk. | [3 problems](https://feedback.minecraft.net/hc/en-us/community/posts/4411116532877-3-problems-with-the-Stronghold-and-how-to-fix-them-Stronghold-variants), [Stronghold revamp](https://feedback.minecraft.net/hc/en-us/community/posts/360049252991-Stronghold-revamp) |
| C5 | Flat finale | The portal room is small and plain for the last door of the game. | [Stronghold revamp](https://feedback.minecraft.net/hc/en-us/community/posts/360049252991-Stronghold-revamp) |
| C6 | Bland look | One kind of brick everywhere, flat walls, no identity. It does not look like a stronghold. | [comment](https://feedback.minecraft.net/hc/en-us/community/posts/4411459361805/comments/4411512170765), [3 problems](https://feedback.minecraft.net/hc/en-us/community/posts/4411116532877-3-problems-with-the-Stronghold-and-how-to-fix-them-Stronghold-variants), [structures thread](https://feedback.minecraft.net/hc/en-us/community/posts/360009230852?page=3) |
| C7 | Seen one, seen all | The same few rooms every time. No reason to visit a second one. | [3 problems](https://feedback.minecraft.net/hc/en-us/community/posts/4411116532877-3-problems-with-the-Stronghold-and-how-to-fix-them-Stronghold-variants), [structures thread](https://feedback.minecraft.net/hc/en-us/community/posts/360009230852?page=3) |
| C8 | Broken by the terrain | Caves cut it apart and sever rooms. Some strongholds come out as a stair and one room. | [Stronghold revamp](https://feedback.minecraft.net/hc/en-us/community/posts/360049252991-Stronghold-revamp), [comment](https://feedback.minecraft.net/hc/en-us/community/posts/4404673639693/comments/4404693177357), ["Weakhold"](https://www.sportskeeda.com/minecraft/weakhold-minecraft-fans-react-player-discovers-hilariously-small-stronghold) |
| C9 | Skipped, not played | Players walk or dig straight to the portal and ignore the rest. Finding the place is arithmetic. Rooms such as the library do nothing once looted. | [comment](https://feedback.minecraft.net/hc/en-us/community/posts/33986098353549/comments/34023017739533), [Shifting strongholds](https://feedback.minecraft.net/hc/en-us/community/posts/45857078335501-Shifting-Strongholds-Unpredictable-world-gen-to-save-speedruns), [library comment](https://feedback.minecraft.net/hc/en-us/community/posts/26926970530317/comments/28123196745613), [structures thread](https://feedback.minecraft.net/hc/en-us/community/posts/360009230852?page=3) |

Two things players ask to keep: the old atmosphere ([comment](https://feedback.minecraft.net/hc/en-us/community/posts/47386541193741-Iron-set-with-stronghold-update)) and the library, which is the one room people praise ([structures thread](https://feedback.minecraft.net/hc/en-us/community/posts/360009230852/comments/6096544944013)).

A tenth complaint, C10, comes from the owner of this design and is echoed in the [Stronghold revamp](https://feedback.minecraft.net/hc/en-us/community/posts/360049252991-Stronghold-revamp) thread: the entrance cannot be found. The thrown eye leads to a point underground, and the player digs down again and again without hitting anything.

## 3. Design goals

Each complaint becomes one goal, and each goal has a rule that can be tested.

| Goal | Answers | The rule in one line | Section | Test |
| --- | --- | --- | --- | --- |
| G1 Findable | C10 | A ritual of twelve eyes yields a compass that points to the entrance, and the entrance is a tower that can be seen from the air. | 6, 7 | T1, T2 |
| G2 One clear way | C1 | One route, always downward, around an open shaft that shows how deep the place goes. | 8 | T4, T5 |
| G3 Grand | C2 | Every fight has a hall of 21 by 15 by 9, and the shaft runs the full depth. | 8 | T6 |
| G4 Escalating | C3 | Five levels of three fights each, every level harder than the one before. | 11 | T8 |
| G5 Fair | C3 | Beds and provisions stand before every level. Death costs one retry and the kit, not the expedition. | 10 | T7 |
| G6 Worth it | C4 | Each level pays every player a reward of his own, and the rewards escalate. | 12 | T9 |
| G7 A finale | C5 | The last champion's fall reveals a lit Nether portal, and beyond it stands a sanctuary built for nothing but the End portal. | 13 | T6, T14, T15 |
| G8 An identity | C6 | Each level has its own theme, and the masonry darkens with depth. | 9, 14 | T10 |
| G9 Whole | C8 | The structure is never truncated, and nothing natural opens into it. | 8, 14 | T3, T11 |
| G10 Played, not skipped | C9 | Three layers of unbreakable material surround the stronghold. The only way in is the Gatehouse, and the only way through is the route. | 8, 10, 12 | T7, T9, T11 |

C7, seen one and seen all, is left for later on purpose. In this first version every stronghold is the same, apart from the interiors of its arenas and their rosters. The owner plans biome-specific versions as a later step.

One constraint sits beside the goals: keep the atmosphere. The stone brick masonry, the iron grates, the lava under the portal and the old rooms all stay, the rooms as reward rooms (section 9).

## 4. Terms

Every term below is used with exactly this meaning in the rest of the document.

| Term | Meaning |
| --- | --- |
| Cell | One unit cube of the world grid. All sizes are in cells and give the walkable inside of a space. |
| Eye | The eye of ender: the item that fills one portal frame. |
| Frame | One of the 12 frame cells of the End portal. The portal opens when all 12 hold an eye. |
| Pedestal | A new placeable object that holds one item floating above it. |
| Keystone pedestal | A pedestal of costlier material that stands at the centre of the ritual. |
| Ritual | The act of setting twelve eyes on twelve pedestals around a keystone pedestal. |
| Ender compass | The new item the ritual produces. Its needle points to the door of a Gatehouse. |
| Gatehouse | The tower on the surface that is the entrance of the stronghold. |
| Axis | The vertical line through the centre of the stronghold. |
| Well | The open square shaft on the axis, from the Gatehouse down to the ceiling of the deep hall. |
| Well stair | The broad stair that winds around the Well. It is the way back up and the fast way down for those who have earned it. |
| Level | One storey of the stronghold: a staging hall, three arenas and a reward room. Levels are numbered from the top. |
| Staging hall | The safe room that opens a level, with beds and provision chests. |
| Arena | A room that holds one encounter. A level has two rank arenas and then one champion arena. |
| Champion | The strongest opponent of a level. |
| Reward room | The quiet room that closes a level and pays its reward. |
| Deep hall | The hall at the foot of the Well. It holds the camp and the Nether portal. |
| Camp | The last staging area, inside the deep hall. |
| Nether | Minecraft's fiery second dimension. One cell there corresponds to eight in the ordinary world. |
| Nether portal | The upright gate between the ordinary world and the Nether. A lit portal is one that is active. |
| Nether roof | The flat top of the Nether's unbreakable ceiling. Players are not meant to reach it, and are known to reach it anyway through exploits. |
| Sanctuary | The structure on the Nether roof that holds the End portal. |
| Unbreakable material | A material that no tool or explosion can break in ordinary play. In Minecraft it is bedrock. |
| Perimeter | The three layers of unbreakable material around the underground stronghold. |
| Encounter | A fight with a fixed roster that starts when a player who has not yet won it enters its arena. |
| Credit | The record that a given player has won a given encounter. Credits are kept per player and per stronghold. |
| Ward | A barrier that lets a player pass only if he holds a named credit. |
| Provision chest | A chest in a staging hall that shows each player his own contents. |
| Kit | The set of gear and food a provision chest issues. |
| Issued item | An item that came from a kit. It carries the curse of vanishing. |
| Curse of vanishing | A property of an item: when its holder dies, the item is destroyed and not dropped. |
| Respawn anchor | Minecraft's device for setting a respawn point in the Nether, where beds do not work. It is made of crying obsidian, is charged with glowstone, and spends one of up to four charges per respawn. |
| Vex | A small hostile flying spirit in Minecraft that passes through solid cells. |

## 5. The role kept from vanilla

The new stronghold is still the way to the one portal, and the portal still asks for twelve eyes. The portal itself moves to the Nether roof, and the way the stronghold is found changes. The facts about the vanilla game in this section come from the [public wiki](https://wiki.ronlab.site/content/minecraftwiki_en_all_maxi_2025-11/Stronghold).

| Aspect | Vanilla | This design |
| --- | --- | --- |
| Purpose | Houses the only portal to the final dimension. | Leads to it. The portal stands in a sanctuary on the Nether roof, reached through a Nether portal at the bottom of the stronghold (section 13). |
| Sites | 128 per world, in 8 rings around the world origin, from 1,280 to 24,320 cells out. | Unchanged, except that each site is nudged to ground fit for a Gatehouse (section 7). |
| Finding it | A thrown eye flies toward the nearest stronghold and leads to a point underground. | A ritual produces a compass that points to the Gatehouse on the surface (section 6). |
| Entrance | None on the surface. The player digs. | A tower on the surface with the stair inside it (section 7). |
| Breaking in | The player may dig in anywhere. | Three layers of unbreakable material surround the stronghold (section 8.6). |
| Portal | 12 frames, each taking one eye. | Unchanged, in the sanctuary. |
| Eyes | Each frame already holds an eye with chance 1 in 10. | No frame holds one. The ritual uses up 12 eyes and the frames take 12 more. |
| Layout | Grown at random from a stair, up to 50 rooms deep and 112 cells out. | One descending series of levels around a central shaft (section 8). |
| Opposition | One silverfish spawner in the portal room. | Fifteen encounters in five escalating levels (section 11). |
| Respawn and supply | None. | Beds and per-player provisions before every level (section 10). |

The vanilla stronghold starts at a stair, and that was the right idea. Here the stair becomes the spine of the whole structure and stands inside a building anyone can find.

## 6. Finding it: the ritual and the compass

The player finds a stronghold by performing a ritual with twelve eyes, which produces an ender compass that points to the stronghold's entrance. The ritual has the same figure as the portal, so the player has built the portal once in miniature before he ever sees it.

### 6.1 The pedestals

- **Pedestal.** A new object crafted from quartz. It can be placed on the ground and holds one item, which floats above it. Using an item on an empty pedestal sets the item there. Using an empty hand on a full pedestal takes it back.
- **Keystone pedestal.** The same object in a costlier material. Which material is a decision for the host game (section 16).

### 6.2 The figure

- Thirteen pedestals stand on level ground, all at the same height, within a square of 5 by 5 cells.
- Twelve ordinary pedestals stand on the edge of the square, 3 on each side. The four corners stay empty.
- The keystone pedestal stands in the middle cell.
- The other eight inner cells stay empty.

### 6.3 The ritual

1. The player sets one eye on each of the twelve pedestals. Each eye floats above its pedestal and can be taken back at any time before the last one is set.
2. When the twelfth eye is set and the figure is valid, the ritual starts by itself and runs for about 5 seconds. During it nothing can be taken.
3. The eyes rise, turn inward, and a stream of light runs from each eye to the keystone. The owner's reference for this animation is the infusion ritual of Thaumcraft, a magic-themed mod for Minecraft in which items on surrounding pedestals visibly flow into a central one.
4. With a flash, the ender compass appears floating above the keystone pedestal.
5. The twelve eyes are gone. They have become the compass. The thirteen pedestals remain and can be picked up and used again.

If the figure is not valid, nothing happens and the eyes simply stay on display.

### 6.4 The ender compass

- Its needle points to the door of the Gatehouse of the stronghold that was nearest to the ritual when the compass was made. It stays bound to that stronghold.
- It points to the entrance, never to the portal.
- Within 16 cells of the door the needle stops and glows: the player has arrived.
- In another dimension the needle spins.
- The compass is an ordinary item. It can be handed over, stored and made again.

### 6.5 The thrown eye

A thrown eye still rises and drifts toward the nearest Gatehouse, then falls and can be picked up again. It never breaks. It gives a rough bearing for a player who has few eyes. The compass is the exact tool.

## 7. The Gatehouse

The entrance is a tower on the surface that nobody can walk or fly past without noticing. A player who has reached the right area never has to dig or guess.

### 7.1 What stands on the surface

- **Tower.** A square tower of 21 by 21 cells on the outside, at least 24 cells high above its plaza. It is taller than any tree the host game grows.
- **Fire.** The top of the tower is an open crown holding a fire that never goes out. At night it is visible from as far as the game draws the world.
- **Plaza.** The tower stands in the middle of a paved square of 53 by 53 cells. Nothing grows on it.
- **Sign.** The paving shows the figure of the ritual at large scale: twelve marks around one. It reads from the air as plainly as from the tower's crown.
- **Door.** One open doorway faces the front. It has no lock and no trick. The compass points here.
- **Inside.** The whole inside of the tower is the mouth of the Well, with a parapet and the head of the Well stair. Looking down, the player sees the fire of the deep hall far below.

### 7.2 Where it stands

- The site given by the host game is moved by up to 96 cells to the nearest spot where a plaza can stand on dry and fairly level land.
- The ground under the plaza is levelled by cutting and filling. The plaza is never buried, overhung or grown over.
- If no land lies within reach, the plaza stands on piers 3 cells above the water, with a landing for boats at the front.
- The Gatehouse is the only part of the stronghold above ground, and it is always built whole.

### 7.3 On maps

If the host game has maps, the Gatehouse shows on them with its own mark.

## 8. Plan

The stronghold is a square spiral around an open shaft. Each turn of the spiral is one level, one storey lower than the last, and the deep hall lies at the foot of the shaft. There is one route and it only goes down.

### 8.1 The route

1. **Gatehouse.** The player enters the tower and takes the Well stair down 16 cells.
2. **Level 1.** The stair's first landing opens into the first staging hall, at the front of the Well. From there the level runs once around the Well: left side, back, right side. Each side is an arena, each a few cells lower than the one before.
3. **Reward.** The level ends in a reward room at the front right corner.
4. **Next level.** A short stair leads from the reward room down into the next staging hall, which lies directly under the previous one.
5. **Levels 2 to 5.** The same turn repeats four more times.
6. **Deep hall.** From the last reward room a longer stair leads down into the deep hall and arrives at the camp. The Nether portal stands in the middle of the hall (section 13).

### 8.2 Reference dimensions

Sizes are width by length by height of the walkable inside. G is the floor of the Gatehouse. F is the floor of the staging hall of the level in question.

| Part | Size | Floor level | Position |
| --- | --- | --- | --- |
| Well | 11 by 11, open to the eye, closed to the body by gratings (8.6) | From G down to the ceiling of the deep hall | On the axis |
| Well stair | 4 wide, winding around the Well | From G down to level 5, with a landing at every level | Between the Well and the rooms |
| Staging hall | 21 by 15 by 7 | F | Front side |
| First rank arena | 21 by 15 by 9 | F minus 3 | Left side |
| Second rank arena | 21 by 15 by 9 | F minus 6 | Back side |
| Champion arena | 21 by 15 by 9 | F minus 9 | Right side |
| Corner stair rooms, 3 per level | 15 by 15 by 7, stepping down 3 | Between the rooms they join | Front left, back left, back right |
| Reward room | 15 by 15 by 7 | F minus 9 | Front right corner |
| Deep hall | 33 by 33 by 13 | 26 below the last staging hall | Centred on the axis, under everything |
| Camp | A terrace of 33 by 9, raised 3 above the hall floor | Deep hall floor plus 3 | Along the front wall of the deep hall |
| Perimeter | 3 cells thick | All around, below and above | Outside everything underground |

- The first staging hall lies 16 below G. Each further level lies 12 lower.
- With 5 levels, the floor of the deep hall lies 90 cells below the Gatehouse.
- Underground, the rooms fit a footprint of 53 by 53 cells, the same square as the plaza above. With the perimeter the footprint is 59 by 59.

### 8.3 Rules of the plan

- **Down only.** Along the route the floor never rises.
- **No branches.** The route has no side passages and no dead ends. The only second path is the Well stair.
- **The depth in sight.** The staging hall and every arena have a grated window onto the Well. A fire burns at the bottom, in the deep hall, and it grows nearer with every level.
- **Progress in sight.** Each staging hall shows its number: as many lit braziers beside its door as levels reached, out of five.
- **No spiral stairs.** The Well stair is 4 wide, in straight flights with landings, around an open shaft.

### 8.4 The Well stair and its wards

- The landing of level 1 is open to everyone.
- The landing of each further level has a ward that passes only players who hold the credit of the champion above it.
- Below the last landing, a final warded flight leads to the camp for players who have beaten the last champion.
- So the Well stair is the way out for everyone, and the fast way back down for a player returning to where he left off.

### 8.5 Depth

Five levels need 97 cells between the surface and the bottom of the world, the perimeter included. Where a site has less, the stronghold is built with fewer levels, and never fewer than 3. The levels left out are the upper ones, so the last champion is always the same.

### 8.6 The unbreakable perimeter

Nobody digs into this stronghold, and nobody digs through it.

- **Three layers.** Three layers of unbreakable material enclose the underground stronghold: on all four sides, underneath, and on top beneath the plaza. In Minecraft the material is bedrock.
- **One opening.** The only gap in the perimeter is the mouth of the Well inside the Gatehouse.
- **Out of sight.** The perimeter lies behind the masonry. From inside, the player sees brick.

Two further rules are added by this draft to close the same hole from the inside. The owner may strike either (section 16).

- **Gratings in the Well.** At every level the Well is crossed by a see-through grating of unbreakable material. The Well shows the depth, but nobody can drop, climb or pour water down it.
- **Cores in the walls.** The walls and floors between rooms have a core of unbreakable material behind their masonry. The only way from one room to the next is the door.

## 9. One level

Every level has the same five beats: prepare, fight, fight, fight the champion, collect. Only the theme changes, and the theme follows the order in which a player meets the game's creatures.

### 9.1 The beats

1. **Staging hall.** Safe. Beds, provision chests, a window onto the Well (section 10).
2. **First rank arena.** The level's ordinary creatures, in 2 waves.
3. **Second rank arena.** The same creatures in harder company, in 3 waves.
4. **Champion arena.** The level's champion with an escort.
5. **Reward room.** Safe. Each player's reward (section 12), then the stair to the next staging hall.

### 9.2 The five themes

The rule is engine-neutral: sort the host game's hostile creatures by the stage of the game at which a player first meets them, and cut the list into five groups. The champion of a group is its strongest creature that is not a one-per-world boss. The table shows what the rule gives for Minecraft, as an illustration.

| Level | Theme | The arenas look like | Rank creatures | Champion | Reward room takes the form of |
| --- | --- | --- | --- | --- | --- |
| 1 | The Night | A walled courtyard under a dark vault | Zombies, skeletons, spiders, creepers | An armoured captain with his guard | The store room |
| 2 | The Depths | A cave of pillars and ledges | Cave spiders, silverfish, slimes, witches | A coven of witches | The fountain room |
| 3 | The Raid | A hall with barricades | Pillagers, vindicators | An evoker beside a ravager | The library |
| 4 | The Deep | A flooded arena with islands | Drowned, guardians | An elder guardian | The cells |
| 5 | The Fire | A hot hall crossed by channels of lava | Blazes, wither skeletons, piglin brutes | A pack of wither skeletons under a swarm of blazes | The forge |

### 9.3 Variation

- Each of the 15 arenas has three interior variants: different cover, heights and entry points for the defenders. The variant is drawn per stronghold.
- Rosters are drawn within fixed strength budgets (section 11), so two strongholds do not field the same waves.
- The reward rooms keep the rooms players know from the old stronghold. The library is always there, with shelves that count for enchanting.

## 10. Staging halls

Before every level stands a safe hall where a player sets his respawn point and draws a kit fit for what comes next. Dying sends him back to this hall with a fresh kit, not back to the surface.

### 10.1 The hall

- **Safe.** No hostile creature can appear in a staging hall or enter one. It is fully lit.
- **Beds.** A group of at least 4 beds. Sleeping in one, or simply using it, sets the player's respawn point here.
- **Provision chests.** At least 2, so players need not queue.
- **Window.** A grated opening onto the Well.
- **Door to the Well stair.** The way out, and the way back in (section 8.4).

There are six such places: one before each of the five levels, and the camp in the deep hall. A seventh, with respawn anchors in place of beds, lies in the sanctuary (section 13.4).

### 10.2 Provision chests

A provision chest shows each player his own contents, as the reward vaults of the trial chambers do in Minecraft. What one player takes does not change what another finds.

- **First opening.** The chest holds the full kit of its level.
- **Refill.** The chest holds a full kit again each time the player respawns at a bed of this stronghold, and each time he returns from the final dimension through its exit. Both use the same mechanism.
- **No refill otherwise.** Walking away and coming back does not refill it.

### 10.3 Kits

Kits escalate with the levels. The rule: kit k is the gear a diligent player would own at the stage of the game where he first meets the creatures of level k. Every kit has the same five parts.

| Part | Contents |
| --- | --- |
| Armour | A full set of the kit's grade |
| Weapons | One for close combat, one ranged with ammunition |
| Tools | What the level's arenas call for, such as a means to break or place cells |
| Aid | The counter to the level's hazard: against drowning on level 4, against fire on level 5 |
| Food | Enough for the three fights |

The sixth kit, at the camp, is the best of all and includes the aids the final dimension calls for.

### 10.4 Issued items

Issued gear is the player's to use and to carry out, within three limits set by the owner. A player who is willing to die again and again for another kit clearly needs it.

- **Gone on death.** Every issued item carries the curse of vanishing. When its holder dies, the item is destroyed and not dropped. Dying for a second kit costs the first.
- **No top grade.** Issued armour is never of the host game's highest grade. In Minecraft that means no netherite: the best issued armour is diamond.
- **Cannot be worked.** Issued armour cannot be repaired, combined, re-enchanted or stripped. In Minecraft the anvil, the workstation for repairing and combining, always answers that the work is too expensive, and the grindstone, the workstation that strips enchantments, refuses the piece.

Rewards carry none of these limits.

## 11. The challenges

A level's challenge is a rush of three encounters with no rest between them, and every level is harder than the last. Nothing can be farmed, and nothing kills without a fair fight.

### 11.1 Encounters

- **Start.** An encounter starts when a player without its credit steps onto the floor of its arena. For players who all hold the credit, the arena stays empty and they walk through.
- **Roster.** The defenders are a fixed roster in waves. The roster grows by half for each further player without credit in the arena.
- **Closed doors.** While the encounter runs, grates close the arena. Defenders cannot leave it.
- **Win.** When the last defender falls, every player in the arena receives the credit, the grates open and the lights come on.
- **Loss.** When no living player without credit remains in the arena, the encounter resets: the defenders vanish and the grates open. Arenas already won stay won.

Fallback for a host game without such a mechanic: creature spawners in each arena that the players may destroy, with a grate that opens when they are gone.

### 11.2 Strength

Strength is counted in a budget that the host game defines, for example the total health and damage of a roster.

| Encounter | Waves | Budget, in units of the level's base |
| --- | --- | --- |
| First rank arena | 2 | 1 |
| Second rank arena | 3 | 1.5 |
| Champion arena | The champion and one escort wave | 2.5 |

- The base of each level is at least 1.5 times the base of the level above.
- The base of level 1 is what a player in kit 1 beats with care.
- Each level is tuned against its own kit. A player who brings nothing but what the staging halls issue can finish the stronghold.

### 11.3 What a death costs

A player who dies in an arena wakes in the staging hall of that level, if he set his bed there. His issued gear vanished when he died, and a fresh kit waits in the chest. The arena he died in has reset. He does not repeat the arenas he had already won. Whatever else he carried lies where he fell, as the host game ordinarily handles it.

### 11.4 What is deliberately absent

- No traps and no hidden rooms. The danger is the fights.
- No one-per-world bosses as champions, by default.
- No defenders outside the arenas. Stairs, staging halls and reward rooms are safe.

## 12. Rewards

Every level ends in a reward that each player collects for himself, once, and the rewards escalate with the levels. Unlike the kits, rewards are kept.

- **Reward vault.** Each reward room holds one vault. It opens for a player who holds the credit of that level's champion, pays him once, and then stays shut for him in this stronghold. Other players are not affected.
- **Escalation.** The tiers are relative to the host game. Common is what a player has in his first hour. Good matches the best gear made from ordinary ore. Rare matches the best the game offers before the final dimension. Unique means obtainable nowhere else.
- **Themed.** A level's reward comes from its own list. The Deep pays in things of the sea, the Fire in things of the fire.
- **Lore.** Each reward room holds one readable fragment about the builders. The five fragments together tell why the place exists and what waits beyond the portal.

| Level | The vault pays |
| --- | --- |
| 1 | 3 good items |
| 2 | 4 good items |
| 3 | 3 good items and 1 rare item |
| 4 | 2 good items and 2 rare items |
| 5 | 3 rare items and 1 unique item |

No reward contains eyes, and no frame holds one at generation. The player brings twelve eyes for the frames, beyond the twelve the ritual used up.

## 13. The deep hall, the Nether portal and the sanctuary

The stronghold does not hold the End portal. The fall of the last champion reveals a lit Nether portal at the foot of the Well, and that portal leads to a sanctuary on the Nether roof, where the End portal stands.

### 13.1 The deep hall

- **Size.** 33 by 33 by 13, centred on the axis. It holds no fight, and no hostile creature can appear in it.
- **Well.** The Well opens in the middle of the ceiling, through its last grating.
- **Dais.** A platform of 9 by 9 stands under the Well, 3 cells high, with steps on all four sides.
- **Shrine.** On the dais stands a closed shrine of stone, with a fire burning before it. That fire is the light the player has seen from every window on the way down.
- **Camp.** The stair from the last reward room arrives on a terrace along the front wall, 3 cells above the floor, overlooking the dais. The camp has at least 4 beds and 2 provision chests, and its kit is the sixth and best (section 10.3).

### 13.2 The reveal

- When a player first wins the last champion, the walls of the shrine sink into the dais. The movement takes about 10 seconds and is heard throughout the Well.
- Inside stands a Nether portal, already lit.
- Its light replaces the firelight at the foot of the Well. It can be seen from every window of the stronghold and from the parapet in the Gatehouse.
- The portal stays revealed for good.

### 13.3 The link

- The portal in the deep hall is paired with one portal in the sanctuary, and only with that one. The pairing is fixed by the design. It does not depend on the host game's search for a nearby portal.
- The sanctuary stands at the place in the Nether that corresponds to the stronghold's axis: the same position divided by eight.
- Both portals are lit when the world is made. Neither can be put out.

### 13.4 The sanctuary

The sanctuary is the one building in the world made for nothing but the End portal, and it must look the part.

- **Place.** It stands on the Nether roof, on the unbreakable ceiling of the Nether, under the open void.
- **Form.** A raised floor of 33 by 33 under a roof carried by columns, open on all four sides. On the flat and empty roof of the Nether it is visible from far away.
- **Arrival.** The Nether portal stands at the front. From it a straight aisle leads to the centre.
- **Staging area.** Beside the arrival portal lies the last staging area. In place of beds it has at least 4 respawn anchors, the Nether's own respawn device, built of crying obsidian and charged with glowstone. They are fully charged when the world is made. It also has 2 provision chests with the sixth kit.
- **End portal.** At the centre, on a dais, the 12 frames form a ring, 3 on each side of an opening of 3 by 3 with the corners empty. It is the figure of the ritual at full size. A pit of lava lies under the opening, behind a rim, as in the vanilla portal room.
- **Material.** The darkest masonry of the stronghold, with the accent material of the plaza and the dais.
- **Safe inside.** It is lit, and no hostile creature can appear inside it.
- **Vexes outside.** A ring of 8 spawners stands on the roof around the sanctuary, 24 cells out from its edge. They spawn vexes, the small flying spirits that pass through walls. Each spawner is fully enclosed in unbreakable material, which stops a pickaxe and does not stop a vex. A spawner wakes only when a player comes within its usual range, so a player who arrives by the portal and stays inside never wakes one. The ring is spaced so that nobody can cross it on foot without waking at least one.

### 13.5 The End portal

Frames accept eyes at any time. Twelve eyes open the portal, as in the vanilla game. Nothing else is needed, and once open it stays open.

A player who set his respawn point at an anchor in the sanctuary and dies in the final dimension wakes beside the End portal, at the cost of one charge, and draws a fresh kit. A player who prefers the beds of the camp below wakes there and walks through the Nether portal again. A player who returns through the final dimension's exit arrives at whichever he chose and finds the chest refilled.

### 13.6 The joke on the roof

No wall and no ward guards the sanctuary from the roof side. This is the owner's intent. A player who has reached the Nether roof by exploit can walk to the sanctuary and use the End portal with twelve eyes, with no ritual and no challenges. He will find that the door he went to such trouble to avoid was standing open up there all along. He will also find the vexes. What he forgoes is everything the stronghold gives: the kits, the rewards and the fights.

## 14. Construction

The stronghold is built whole, sealed against the terrain, and its masonry tells the player how deep he is.

### 14.1 Masonry

- **Common ground.** The Gatehouse, the Well, the Well stair, the staging halls and the reward rooms use the vanilla stone brick family throughout, so the safe parts of the stronghold look alike at every depth.
- **Darkening.** The share of dark deep-stone brick in that masonry grows with each level, from none in the Gatehouse to all of it in the deep hall and the sanctuary.
- **Decay.** Moss and cracks are heavy near the surface and absent at the bottom.
- **Arenas.** Each arena is dressed in the materials of its theme (section 9.2) inside a frame of the common masonry.
- **Accent.** One material used nowhere else in the world marks the twelve marks of the plaza, the rims of the Well windows, the shrine and the dais of the End portal.

### 14.2 Relief

- No wall longer than 8 cells is flat. Pilasters, niches or arches break it at least every 4 cells.
- Every arena, the deep hall and the sanctuary have a vaulted or stepped ceiling.

### 14.3 Meeting the terrain

- **Built last.** The stronghold is placed after caves and other underground features and replaces whatever lies in its cells.
- **Enclosed.** The perimeter of section 8.6 is always built in full, also where it borders an open cave, water or lava. Nothing natural opens into the stronghold anywhere.
- **Complete.** Every part of the levels that are built is built in full. A stronghold missing its deep hall, a staging hall, a stair or its sanctuary must be impossible.

### 14.4 Fixed by the seed

Arena variants, rosters, reward lists and the number of levels are a fixed function of the world seed and the site. The same world always holds the same strongholds.

## 15. Acceptance tests

An implementation conforms when it passes every test below. T1 to T15 can be checked by a program or a scripted player. T16 needs a person.

| Id | Test | Passes when | Goal |
| --- | --- | --- | --- |
| T1 | Ritual | A valid figure with 12 eyes yields one compass above the keystone after about 5 seconds, and the 12 eyes are gone. With 11 eyes, with a pedestal in a corner, or with one pedestal a cell higher, nothing happens and every eye can be taken back. | G1 |
| T2 | Compass and Gatehouse | Following the needle from 1,000 cells away ends at the door, and the needle glows within 16 cells. At night the tower's fire is visible from the limit of drawing distance. Over 100 sites, every Gatehouse stands whole on a clear plaza. | G1 |
| T3 | Completeness | Every part of table 8.2 exists for every level built. There are six places with beds. The sanctuary exists, its portal has 12 empty frames, and its staging area has at least 4 fully charged respawn anchors. | G9 |
| T4 | One way down | Along the route the floor never rises. Every room on the route has one way in and one way on, apart from windows and the door to the Well stair. | G2 |
| T5 | Depth in sight | From the parapet in the Gatehouse and from the window of every staging hall and arena, the light at the foot of the Well is in line of sight. | G2 |
| T6 | Sizes | All sizes of table 8.2 and section 13 are met. The deep hall has the largest floor of any room underground. | G3, G7 |
| T7 | Respawn and provisions | A player sets his bed on level 3, draws the kit, and dies in the champion arena. His issued items are destroyed and not dropped. He wakes in the staging hall of level 3, and the chest holds a full kit. The two rank arenas stay won and the champion arena has reset. Leaving and re-entering the hall does not refill the chest. Two players opening one chest each find a full kit. No issued armour is of the top grade, and neither the repair workstation nor the stripping workstation accepts it. | G5, G10 |
| T8 | Escalation | Budgets follow table 11.2, and each level's base is at least 1.5 times the one above. A scripted player using only issued kits can finish every level. | G4 |
| T9 | Rewards | Each vault pays a player with the level's credit exactly once, pays nothing without it, and pays what table 12 states. | G6, G10 |
| T10 | Look | Each arena carries its theme. The share of dark brick in the common masonry rises with every level. No flat wall exceeds 8 cells. | G8 |
| T11 | Perimeter | Three layers of unbreakable material lie around, under and over the underground stronghold, with the mouth of the Well as the only gap. A player with the best tools and explosives of the host game cannot enter except by the Gatehouse, cannot descend the Well, and cannot pass from one room to another except by its door. The number of levels is the largest that fits the site, at least 3 and at most 5. | G9, G10 |
| T12 | Wards | A player without the needed credit cannot pass a warded landing of the Well stair. A player with it can. | G2 |
| T13 | Seed | The same world generated twice gives identical strongholds and sanctuaries. | G9 |
| T14 | Reveal and link | Before the last champion has fallen, the shrine is closed and no portal can be reached. Afterwards the portal stands open and lit. Stepping through it arrives in the sanctuary of this stronghold. Stepping back arrives in the deep hall. | G7 |
| T15 | Sanctuary | It stands on the Nether roof at the stronghold's position divided by eight. It can be seen from 100 cells away on the roof and entered on foot from any side. Twelve eyes open its portal for a player who has never entered the stronghold. Eight vex spawners ring it at 24 cells, each enclosed in unbreakable material. A player arriving by the portal wakes none of them, and a player crossing the roof on foot wakes at least one and cannot break it. | G7 |
| T16 | First visit, with a person | A player who has never seen the design is given a compass 500 cells from a stronghold. He reaches the first staging hall without digging a single cell and without asking where the entrance is. | G1, G2 |

## 16. Open decisions and sources

The owner has settled four things: the ritual uses up its eyes, issued gear follows the limits of 10.4, the stronghold is enclosed in unbreakable material, and all strongholds are identical until biome-specific versions follow. Eleven decisions remain. Each has a default, so Robert can start without them. The first three follow from the owner's latest direction and matter most.

| No. | Decision | Default in this draft | Alternative |
| --- | --- | --- | --- |
| 1 | Eyes for the frames | 12 more. A player who takes the stronghold route spends 24 eyes, and one who walks in from the Nether roof spends 12. | The level rewards pay 12 eyes back, so both routes cost 12. |
| 2 | Unbreakable inside | On: gratings in the Well and cores in the inner walls (8.6). Without them a player can drop down the Well or tunnel past the arenas. | Off: only the outer perimeter, as the owner stated it. |
| 3 | Issued weapons and tools | They carry the curse of vanishing only. The cap on grade and the ban on working apply to armour, as the owner stated it. | The same cap and ban for weapons and tools. |
| 4 | The thrown eye | Still drifts toward the Gatehouse and never breaks. | Does nothing when thrown. The ritual is the only way. |
| 5 | Keystone material | For the host game to choose. In Minecraft, a block of a precious ore would fit. | Any material clearly costlier than quartz. |
| 6 | Number of levels | 5 | 3 or 4 for a shorter stronghold, with the themes merged. |
| 7 | Themes and champions | The five of table 9.2, with no one-per-world bosses. | A sixth level, or a one-per-world boss as the last champion. |
| 8 | Which stronghold a compass serves | The one nearest to the ritual, fixed when the compass is made. | Always the nearest to wherever the compass is. |
| 9 | Beds per staging hall | 4 | As many as the host game's largest party. |
| 10 | Number of sites | The host game's own. Every site also gets its own sanctuary on the roof. | Fewer, since one stronghold is now a long expedition. |
| 11 | Charges of the respawn anchors | Full when the world is made. After that the players recharge them with glowstone, as usual. | They recharge by themselves, so the last staging area never runs dry. |

### Sources

Opened and read:

- [Stronghold revamp](https://feedback.minecraft.net/hc/en-us/community/posts/360049252991-Stronghold-revamp), feedback thread with about a dozen comments.
- [Discussion of generated structures, page 3](https://feedback.minecraft.net/hc/en-us/community/posts/360009230852?page=3), feedback thread.
- [Stronghold](https://wiki.ronlab.site/content/minecraftwiki_en_all_maxi_2025-11/Stronghold), Minecraft Wiki, November 2025 snapshot, for section 5.

Read as search excerpts only: the other posts and articles linked in section 2.

Not consulted: the game's code, and the stronghold mods that the search turned up. Their names appeared in results. Their designs were not read, so that this design owes them nothing.
