# Minecraft 26.3 Nether skeleton spawn spec

Dec 5, 2026 · @Asger

## Answer

Skeletons spawn naturally in only two places in the Nether: soul sand valley, where 28.2% of monster groups are skeletons, and Nether fortresses, where 7.1% are. Nether wastes, crimson forest, warped forest and basalt deltas never spawn them outside a fortress.

| Where | Chance a monster group is skeletons | Most skeletons per group | Extra limit |
| --- | --- | --- | --- |
| Soul sand valley, outside fortresses | 20 / 71 = 28.2% | 4 (group size 5, cluster cap 4) | Spawn cost: about 3.3 blocks of space per nearby charged mob |
| Inside a fortress, any biome | 2 / 28 = 7.1% | 4 | Spawn cost too, if the fortress is in soul sand valley |
| Other Nether biomes | 0% | none |  |

How many skeletons appear per minute depends on how much valid, dark floor there is and on the monster cap, so this spec gives the rules rather than one rate. Every number is from the 26.3 data files and client bytecode.

## Biome spawn tables

Of the five Nether biomes, only soul sand valley lists the skeleton. There it is picked for 20 of every 71 monster groups (28.2%). In 26.3 the spawn lists sit in each biome's `minecraft:gameplay/natural_mob_spawns` attribute, set as an overlay. The Nether dimension type sets no list of its own.

| Biome | Skeleton weight | Total monster weight | Skeleton share of monster groups | Group size |
| --- | --- | --- | --- | --- |
| Soul sand valley | 20 | 71 (skeleton 20, ghast 50, enderman 1) | 28.2% | 5 |
| Nether wastes | none | 168 | 0% | none |
| Crimson forest | none | 15 | 0% | none |
| Warped forest | none | 1 | 0% | none |
| Basalt deltas | none | 140 | 0% | none |

A group of 5 does not mean 5 skeletons appear. The Spawn cycle section covers how the group size is used. Skeletons also never come from the creature list (strider only) in any Nether biome.

## Nether fortress override

Inside a fortress, the skeleton is picked for 2 of every 28 monster groups (7.1%), whatever the biome around it. The fortress list replaces the biome's monster list completely, so soul sand valley's weight 20 does not apply there.

| Mob | Weight | Share | Group size |
| --- | --- | --- | --- |
| Blaze | 10 | 35.7% | 2 to 3 |
| Wither skeleton | 8 | 28.6% | 5 |
| Zombified piglin | 5 | 17.9% | 4 |
| Magma cube | 3 | 10.7% | 4 |
| Skeleton | 2 | 7.1% | 5 |

The list applies at a spawn position in either of two cases:

- The position is inside the bounding box of one of the fortress's pieces. This is the fortress structure's `spawn_overrides` data, with `bounding_box: piece`. Fortresses can generate in every Nether biome.
- The block below the position is nether bricks and the position is inside a fortress. This case is built into the code with the same five entries and weights.

The override covers the monster category only. Striders still come from the biome's creature list.

## Spawn cost budget

In soul sand valley, each new skeleton must keep its distance from the skeletons, ghasts, endermen and striders already there. One existing mob blocks a new skeleton within about 3.3 blocks. Biome spawn costs set the limit. They act like electric charges: each mob with a cost is a point charge, and a new mob may spawn only where its added energy stays within its budget.

```latex
E = q_\text{new} \sum_i \frac{q_i}{d_i} \le B_\text{new}
```

| Term | Meaning | Soul sand valley value |
| --- | --- | --- |
| q\_new | Charge of the mob trying to spawn | skeleton 0.7 |
| q\_i | Charge of each existing mob with a cost, at its own position's biome | 0.7 for skeleton, ghast, enderman, strider |
| d\_i | Straight-line distance in blocks from the spawn position to mob i |  |
| B\_new | Energy budget of the mob trying to spawn | skeleton 0.15 |

With those values a skeleton may spawn only where the sum of 1/d over nearby charged mobs is at most 0.306. One mob at 3.27 blocks uses the whole budget; two mobs each need to be 6.5 blocks away; ten mobs each 33 blocks away.

- The charges come from every loaded mob in a spawnable chunk whose biome gives its type a cost, counted once when the spawn pass starts. Each mob spawned during the pass adds its own charge right away.
- The fortress list does not switch costs off. The cost is looked up from the biome at the position, so a fortress inside soul sand valley still applies it.
- No other Nether biome gives the skeleton a cost. Warped forest has a cost for endermen only.

## Spawn cycle

Monster spawning runs every game tick (20 per second) for every spawnable chunk, while the monster count is under the cap. One pass per chunk makes at most 4 skeletons.

**Each tick, per chunk:**

1. Check the caps. The global monster cap is 70 × spawnable chunks / 289 (289 = 17 × 17, one player's area). The per-player local cap is checked per chunk too. If either is full, the chunk skips monster spawning this tick.
2. Pick a center: x and z uniformly inside the chunk, y uniformly between the world's minimum y and the top of the `WORLD_SURFACE` heightmap + 1. In the Nether that top is the bedrock roof, so y runs over roughly the full 0 to 128 range. If the center block is a solid full block, the pass ends.
3. Run 3 packs from that center. Each pack starts back at the center and takes a random walk: each step moves x and z by (random 0 to 5) − (random 0 to 5), with y unchanged.
4. A pack first tries 1 to 4 steps (the ceiling of a random float × 4). At its first step that is far enough from players, it picks one mob type from the list for that position (fortress list or biome list) and resets its step count to that entry's group size: 5 for skeletons. Every mob in a pack is the same type.
5. Each step spawns one skeleton if all checks below pass. The chunk pass stops when 4 mobs have been spawned in total (the default cluster cap, which skeletons do not override).

**Checks at each step:**

| Check | Rule |
| --- | --- |
| Player distance | At least 24 blocks from the nearest player; at most 128 blocks (the monster despawn distance) |
| World spawn | In the Nether the world spawn point does not apply |
| List | The type is still in the list at the new position (walking out of a fortress piece can drop it) |
| Placement | On the ground: a solid top face below, a free space for the mob's height |
| Light | Block light at most 7. The Nether's block-light limit is 15, so only that brightness test counts |
| Difficulty | Not Peaceful |
| Collision | The skeleton's box (0.6 × 1.99 blocks) is free of blocks and entities |
| Spawn cost | The energy test from the Spawn cost budget section, in soul sand valley |

## Gaps

Three parts are summarized here rather than specified in full:

- **Local mob cap.** The per-player cap is checked but its formula is not written out. In vanilla it spreads the 70-monster cap over the chunks near each player.
- **On-ground placement.** The exact block rules behind the placement check (which blocks count as a valid floor, fluids, powder snow and so on) are not listed.
- **Expected rate.** No skeletons-per-minute figure is given. It depends on the terrain, so a fair number would need a simulation on real chunks.

Only natural spawning is covered. Spawners, commands and spawn eggs are not, and the Nether has no skeleton spawners. Wither skeletons are a separate mob, at weight 8 in the fortress list.
