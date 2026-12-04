# Cleanroom specification: four hostile creatures

Dec 2, 2026 · @Asger

## 1. Scope and provenance

This document describes four hostile creatures of Minecraft: Java Edition as a player can observe them: the zombie, the skeleton, the creeper and the wither skeleton. It is written in terms that do not depend on any programming language or engine.

- **Roles.** This is the output of Gary, the describer in a cleanroom split. Robert, the implementer, builds from this document alone.
- **In scope.** For each creature: its body, where it appears, how it notices and pursues the player, how it attacks, its special rules and what it drops.
- **Out of scope.** The general spawning system, path finding, the armour rule and the look and sound of the creatures. Also their variants: husk, drowned, zombie villager, stray, bogged and parched. The spider was in the first draft and was removed at the owner's request.
- **Inputs consulted.** The public wiki page of each of the four creatures. No game code was read for this document. Each page is long, and only its first part was read, which covers the figures and much of the behaviour.
- **Tags.** Every rule that the consulted pages do not state is tagged **(V)**: verify in the running game. Many behaviour rules carry the tag, because the part of each page that describes behaviour was only partly read. Section 9 gives tests, and section 10 says how to close the tags.

## 2. Terms

| Term | Meaning |
| --- | --- |
| Cell | One unit cube of the world grid. Distances are in cells. |
| Tick | The world's fixed time step: 1/20 of a second. |
| Point | One unit of health. The player has 20. One heart on screen is 2 points. |
| Light level | The brightness of a cell, from 0 for full darkness to 15 for open daylight. |
| Difficulty | The world setting Easy, Normal or Hard. A fourth setting, Peaceful, removes all five creatures. |
| Regional difficulty | A value the game derives from the difficulty, the age of the world and the time players have spent in the area. Some chances grow with it. How it is computed is out of scope. |
| Target | The creature or player that a creature is currently trying to reach or hit. |
| Detection range | The distance within which a creature can take a target. |
| Line of sight | No solid cell lies between the eyes of the creature and its target. |
| Pack | The group in which the spawning system places creatures of one kind at once. |
| Undead | A family of creatures with shared rules (section 3.5). The zombie, the skeleton and the wither skeleton belong to it. |
| Looting | An enchantment on the killer's weapon, in levels I to III, that raises drops. |
| Experience | The points a player collects from a kill, used for enchanting. |

## 3. Rules shared by all four

All four creatures appear in darkness, take the player as target on sight, close in, and attack about once per second. The sections on each creature state only what differs.

### 3.1 Appearing

- A creature appears on top of a solid cell, in a space large enough for its body.
- In the ordinary world the light level at that spot must be 0. This holds for the zombie, the skeleton and the creeper.
- None of them appears in mushroom fields or in the deep dark.
- The spawning system places them in packs of 4, and the wither skeleton in packs of 5.
- None of them exists on Peaceful.
- A creature never appears within 24 cells of a player. It vanishes at once when no player is within 128 cells, and may vanish at random when none has been within 32 cells for a while. **(V)**

### 3.2 Noticing

- A creature takes a player as target when the player is within its detection range and in line of sight. **(V)** for the need of line of sight, creature by creature.
- A sneaking player is noticed at a shorter distance. The creeper's page gives 14 cells in place of 16.
- A player wearing the head of a creature's own kind halves that creature's detection range. The page states this for the creeper.
- A creature hurt by another creature or by a player takes the attacker as target. **(V)**

### 3.3 Closing in and striking

- A creature walks toward its target by the shortest walkable route. Route finding is out of scope.
- A creature that fights hand to hand strikes when the target is within arm's reach, and at most once per second. **(V)**
- Speeds are given on the game's own scale, on which a walking player is 0.1. **(V)** for that reference. Only the ratios between creatures matter.

### 3.4 Difficulty

Damage is stated for Normal. On Easy it is half of that plus 1 point. On Hard it is one and a half times that. The rule is **(V)** as a rule, and it reproduces every per-difficulty figure on the consulted pages: 3 becomes 2.5 and 4.5, 8 becomes 5 and 12, and 43 becomes 22.5 and 64.5.

### 3.5 The undead

These rules are **(V)**.

- Effects that heal the living harm the undead, and effects that harm the living heal them.
- The undead are immune to poison and to regeneration.
- The zombie and the skeleton burn in daylight (sections 5 and 6). The wither skeleton does not.

### 3.6 Drops

- Ordinary drops fall whatever killed the creature.
- Experience and rare drops fall only when the kill is by a player or by a player's tamed wolf.
- Each level of Looting raises the largest possible count of an ordinary drop by 1.
- Each of the four gives 5 experience. The page states this for the creeper. **(V)** for the other three.

## 4. The four at a glance

All four have 20 points of health. They differ in how they hurt the player: by hand, by arrow, by explosion, or by a withering blow.

| Creature | Health | Body, width by height | Speed | Attack on Normal | Detection range | Ordinary drops |
| --- | --- | --- | --- | --- | --- | --- |
| Zombie | 20, with 2 armour points | 0.6 by 1.95 | 0.23 **(V)** | 3, by hand | 35 **(V)** | Rotten flesh, 0 to 2 |
| Skeleton | 20 | 0.6 by 1.99 | 0.25 **(V)** | 3 to 5, by arrow | 16 **(V)** | Bone, 0 to 2. Arrow, 0 to 2 |
| Creeper | 20 | 0.6 by 1.7 | 0.25 **(V)** | Up to 43, by explosion | 16 | Gunpowder, 0 to 2 |
| Wither skeleton | 20 | 0.7 by 2.4 | 0.25, and 0.3125 when attacking | 8, by stone sword, plus withering | 16 **(V)** | Coal, 0 to 1. Bone, 0 to 2 |

## 5. Zombie

The zombie is the plain foot soldier: it sees far, walks straight at its target and hits by hand. Its special rules are daylight, doors, reinforcements and its young.

### 5.1 Body

- 20 points of health and 2 armour points of its own.
- 0.6 wide and 1.95 high. It needs 2 cells of headroom.
- 1 in 20 zombies is a baby: 0.3 wide and 0.975 high, the same health, much faster, and it never grows up. A baby fits through a gap of one cell. It gives 12 experience where an adult gives 5.

### 5.2 Equipment

The chances are from the public page. Where a range is given, the chance grows with regional difficulty.

| Item | Easy | Normal | Hard |
| --- | --- | --- | --- |
| Carries a weapon | 1% | 1% | 5% |
| Wears armour | 0% | 0 to 15% | 1.875 to 15% |
| Can pick up items it walks over | 0% | 0 to 55% | 6.875 to 55% |

- A weapon is an iron sword 1 time in 3 and an iron shovel 2 times in 3. It is held in the left hand by 1 zombie in 20.
- Armour always includes a helmet. The material is leather 23.6%, copper 32.2%, gold 33.3%, chain 9.7%, iron 1.1%, diamond 0.04%.
- Worn armour does not wear out, except a helmet in daylight (5.4).

### 5.3 Behaviour

- **Targets.** Players. Also villagers, wandering traders, iron golems and baby turtles. **(V)**
- **Detection range.** 35 cells, the longest of the four. **(V)**
- **Attack.** 3 points by hand on Normal, 2.5 on Easy and 4.5 on Hard. A carried weapon adds its own damage. **(V)** for the weapon.
- **Turtle eggs.** A zombie walks to turtle eggs and tramples them. **(V)**

### 5.4 Daylight

These rules are **(V)**.

- A zombie catches fire when it is day, the sky is open directly above it, and it stands neither in water nor in rain.
- A helmet prevents this. The helmet loses durability in its place and eventually breaks.
- Babies burn like adults.
- A zombie does not seek shade. It keeps after its target while burning.

### 5.5 Doors

On Hard, some zombies can break wooden doors. Such a zombie stops at a closed door on its route and beats on it until it breaks, after about 12 seconds. On Easy and Normal no zombie breaks doors. **(V)**

### 5.6 Reinforcements

On Hard only, a zombie that is hurt may call another zombie, which appears nearby. The chance is between 0 and 10% for each zombie, from the public page. The newcomer appears 7 to 40 cells away, in a spot where a zombie could ordinarily appear. **(V)** for the distance.

### 5.7 Drops

- Rotten flesh, 0 to 2.
- Rarely, to a player or his wolf: an iron ingot or a carrot, each with chance 0.83%. A potato has the same chance. **(V)** for the potato.
- What it carries or wears, each piece with chance 8.5%. **(V)**

## 6. Skeleton

The skeleton fights at a distance: it keeps its target in view, sidesteps, and shoots arrows that fly in an arc. It burns in daylight like the zombie, and unlike the zombie it runs for shade.

### 6.1 Body and equipment

- 20 points of health, no armour of its own. 0.6 wide and 1.99 high.
- It carries a bow, in the left hand for 1 skeleton in 20. Bow and occasional armour may be enchanted.

### 6.2 Appearing

- In the ordinary world as in 3.1.
- In the Nether, in soul sand valleys, at light level 7 or less, in packs of 4.
- In a Nether fortress, 1 time in 5 in place of a wither skeleton.

### 6.3 Shooting

The arrow damage is from the public page. The rest of this subsection is **(V)**.

- **Range.** It starts to shoot when its target is within 15 cells and in line of sight.
- **Draw.** It draws the bow for 1 second before each shot.
- **Pace.** One shot every 2 seconds on Easy and Normal, and every second on Hard.
- **Aim.** It aims above the target to allow for the drop of the arrow. Its aim scatters, most on Easy and least on Hard.
- **Movement.** While shooting it circles sideways. It backs away from a target that comes close and steps forward when the target is far.
- **Damage.** An arrow does 2 to 4 points on Easy, 3 to 5 on Normal and 4 to 8 on Hard.
- **Without a bow.** It walks up and hits by hand for 2 points.

### 6.4 Other rules

These rules are **(V)**.

- **Daylight.** It catches fire under the same conditions as a zombie (5.4), and a helmet protects it the same way.
- **Shade.** By day it stays out of the sun: it will not leave shade without a target, and it heads for shade or water when it burns.
- **Wolves.** It runs from wolves.
- **Stray arrows.** A creature hit by a skeleton's arrow takes the skeleton as target. Skeletons can thus be made to fight other creatures, and each other.

### 6.5 Drops

- Bone, 0 to 2. Arrow, 0 to 2.
- Its bow, with chance 8.5%. **(V)**
- A skeleton skull, when a charged creeper's explosion kills it.

## 7. Creeper

The creeper has no attack but itself: it walks up to its target without a sound, hisses for a second and a half, and explodes. Most of this section comes from the public page.

### 7.1 Body

- 20 points of health. 0.6 wide and 1.7 high.
- Speed 0.25. **(V)**
- Daylight does nothing to it. **(V)**

### 7.2 The fuse

- **Detection range.** 16 cells, 14 for a sneaking player, and half for a player wearing a creeper's head.
- **Start.** The fuse starts when the creeper is within 3 cells of its target.
- **Length.** 1.5 seconds, which is 30 ticks. The creeper hisses and swells while it runs.
- **Cancel.** The fuse is cancelled when the target gets more than 7 cells away, when line of sight is broken at any moment of the countdown, when the creeper is knocked back out of range, or when it dies.
- **Unwinding.** A cancelled fuse runs back down at the same pace and can start again. **(V)**
- **Forced.** Using flint and steel or a fire charge on a creeper lights it. It then explodes whatever its target does.
- **Falling.** A fall adds to the fuse: one and a half times the distance fallen, in ticks, up to 5 ticks short of the full length. A creeper that falls more than 16 cells onto its target can explode 5 ticks after landing.

### 7.3 The explosion

- **Power.** 3 on the game's explosion scale. For comparison, a charged creeper has 6.
- **Damage.** At the centre and without cover, up to 43 points on Normal, 22.5 on Easy and 64.5 on Hard. Damage falls with distance and with cover. How explosions work in general is out of scope.
- **The world.** The explosion destroys cells around it. A world setting can forbid creatures to damage the world, and then it destroys none. **(V)** for the setting.
- **The creeper.** It is gone, and drops nothing. **(V)** for the drops.
- **Effects.** If the creeper carried status effects, the explosion leaves a lingering cloud with those effects.

### 7.4 Cats

A creeper flees from cats and ocelots that come within 6 cells, and moves faster in flight than in pursuit.

### 7.5 Charged creeper

- A creeper becomes charged when lightning strikes within 4 cells of it.
- Its explosion has power 6 and does up to 85 points on Normal, 43.5 on Easy and 127.5 on Hard.
- When its explosion kills a zombie, skeleton, wither skeleton, piglin or another creeper, that creature drops its head. If the explosion kills several such creatures, only one of them, chosen at random, drops a head.

### 7.6 Drops

- Gunpowder, 0 to 2.
- One music disc, when a skeleton, stray, bogged or wither skeleton kills it.
- A creeper head, when a charged creeper's explosion kills it.
- 5 experience.

## 8. Wither skeleton

The wither skeleton is the tall swordsman of the Nether fortress. It hits far harder than a zombie, and every hit leaves a withering that keeps taking health.

### 8.1 Body and equipment

- 20 points of health. 0.7 wide and 2.4 high, so it needs 3 cells of headroom and cannot follow a player through an opening 2 cells high.
- Speed 0.25 at rest and 0.3125 when attacking.
- It carries a stone sword, in the left hand for 1 in 20.

### 8.2 Appearing

- Only in Nether fortresses, at light level 7 or less, in packs of 5.
- The places that count as fortress are those of section 9 of the Nether Fortress specification: inside the box of one piece, or on nether bricks inside the overall box.
- It is drawn from the fortress list with weight 8 out of 28. One time in 5, a skeleton appears in its place.

### 8.3 Attack

- A sword hit does 8 points on Normal, 5 on Easy and 12 on Hard.
- Each hit also withers the target for 10 seconds. Withering takes 1 point every 2 seconds, so 5 points in all if it is not renewed.
- Withering can kill. In that it differs from poison, which stops at the last point. **(V)**

### 8.4 Behaviour

These rules are **(V)**.

- **Detection range.** 16 cells.
- **Targets.** Players, iron golems and baby turtles. Piglins attack it on sight, and it fights back.
- **Fire.** It is immune to fire and lava, and to withering.
- **Daylight.** It does not burn.
- **Wolves.** It runs from wolves, as the skeleton does.
- **Items.** It may pick up items it walks over. Given a bow, it shoots burning arrows.

### 8.5 Drops

- Coal, 0 or 1, on average 1 time in 3.
- Bone, 0 to 2.
- A wither skeleton skull with chance 2.5%, plus 1 point in 100 per level of Looting, and only when a player or his wolf makes the kill.
- A skull always, when a charged creeper's explosion kills it.
- Its stone sword, with chance 8.5%. **(V)**

## 9. Acceptance tests

Each test uses a player with 20 points and no armour on Normal, unless it says otherwise. Run in the real game, the same tests settle the **(V)** rules.

| Id | Setup | Expected | Sections |
| --- | --- | --- | --- |
| M1 | A sealed room at light level 1, and the same room at light level 0. | Nothing appears in the lit room. In the dark one zombies, skeletons and creepers appear, in packs of up to 4. | 3.1 |
| M2 | Let an unarmed zombie land one hit, on each difficulty. | 2.5 points on Easy, 3 on Normal, 4.5 on Hard. | 3.4, 5.3 |
| M3 | Put each of the four under open sky at noon. Repeat the zombie and the skeleton with a helmet, under a roof, and standing in water. | The zombie and the skeleton burn. With a helmet, a roof or water they do not, and the helmet wears. The other two never burn. | 5.4, 6.4, 8.4 |
| M4 | On Hard, hurt a zombie several hundred times in a dark open field. Repeat on Normal. | On Hard further zombies appear nearby now and then. On Normal none ever does. | 5.6 |
| M5 | Stand 10 cells from a skeleton in plain view, on Normal and on Hard. | One arrow every 2 seconds on Normal, every second on Hard. Hits of 3 to 5 on Normal and 4 to 8 on Hard. | 6.3 |
| M6 | Let a skeleton's arrow hit a zombie. | The zombie turns on the skeleton. | 6.4 |
| M7 | Walk to within 3 cells of a creeper and stand still. | It hisses and explodes 30 ticks later. | 7.2 |
| M8 | Repeat M7, and back away beyond 7 cells before the 30 ticks are up. Repeat again, stepping behind a wall. | No explosion in either case. The creeper resumes its approach. | 7.2 |
| M9 | Take a creeper's explosion at its centre, on each difficulty. Repeat with a charged creeper. | Up to 22.5, 43 and 64.5 points. Charged: up to 43.5, 85 and 127.5. | 7.3, 7.5 |
| M10 | Bring a cat within 6 cells of a creeper that is chasing the player. | The creeper turns and flees, faster than it chased. | 7.4 |
| M11 | Take one hit from a wither skeleton and walk away. | 8 points at once, then 5 more over 10 seconds, 1 every 2 seconds. | 8.3 |
| M12 | Stand behind an opening 2 cells high, then behind one 3 cells high. | A zombie passes both. A wither skeleton passes only the second. | 8.1 |
| M13 | Kill 1,000 of each by hand, without Looting. | Average drops per kill: 1 rotten flesh, 1 bone and 1 arrow, 1 gunpowder, a third of a coal and 1 bone. About 25 skulls. | 5.7 to 8.5 |

## 10. Open points and sources

The figures in this document are well covered by the public pages. The behaviour is not: seven groups of rules rest on the author's unverified knowledge.

| No. | Open point | Where | Settled by |
| --- | --- | --- | --- |
| 1 | The shared rules: distances for appearing and vanishing, line of sight, retaliation, one strike per second, the difficulty rule, the undead rules, 5 experience for three of the four. | 3 | M1, M2, direct trial |
| 2 | Speeds of the zombie, the skeleton and the creeper, and the reference value of the player. | 4 | Timing a walk over a measured distance |
| 3 | Zombie: detection range of 35, its other targets, daylight, doors, where reinforcements appear, the potato, and the 8.5% for carried items. | 5 | M3, M4, direct trial |
| 4 | Skeleton: everything about shooting except the damage, plus daylight, shade, wolves and stray arrows. | 6 | M5, M6, M3 |
| 5 | Creeper: its speed, the unwinding of a cancelled fuse, the world setting, and that it drops nothing when it explodes. | 7 | M8, direct trial |
| 6 | Wither skeleton: its whole behaviour list, that withering can kill, and the 8.5% for its sword. | 8 | M11, direct trial |
| 7 | The damage a carried weapon adds to a zombie's hit. | 5.3 | M2 with an armed zombie |

Two ways to close these: read the rest of each public page, of which only the first part was read, or check against the game's code as was done for water. The classes for these creatures were not in the jar subset.

### Sources

All four pages were read in a November 2025 snapshot of the Minecraft Wiki, first part only.

- [Zombie](https://wiki.ronlab.site/content/minecraftwiki_en_all_maxi_2025-11/Zombie): health, armour, sizes, damage, appearing, babies, equipment chances, reinforcements, drops.
- [Skeleton](https://wiki.ronlab.site/content/minecraftwiki_en_all_maxi_2025-11/Skeleton): health, size, arrow damage, appearing, equipment, drops.
- [Creeper](https://wiki.ronlab.site/content/minecraftwiki_en_all_maxi_2025-11/Creeper): health, size, the fuse, the explosion, cats, charging, drops.
- [Wither Skeleton](https://wiki.ronlab.site/content/minecraftwiki_en_all_maxi_2025-11/Wither_Skeleton): health, size, speeds, damage, withering, appearing, drops.
