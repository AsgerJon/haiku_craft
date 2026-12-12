# Minecraft 26.3 elytra spec, with dyeing and trims

Dec 12, 2026 · @Asger

## Overview

The elytra is a chest-slot item that lets its wearer glide. Two things this spec adds are not part of vanilla 26.3: dyeing the elytra and putting armor trims on it. In 26.3 neither works, because the elytra is not in the dye recipes and not in the `trimmable_armor` tag.

| Part | Status in this spec |
| --- | --- |
| Item, gliding, flight physics, wear, rocket boost | Vanilla 26.3, as the game does it |
| Leather armor dyeing | Vanilla 26.3, as the game does it |
| Elytra dyeing | **Addition**: works exactly like leather armor dyeing |
| Armor trims | Vanilla 26.3 for armor; **addition** for the elytra |

Vanilla numbers come from the 26.3 client jar: its data files and its bytecode (the compiled Java code), read with the JDK disassembler `javap`.

## Item

The elytra is a single, unstackable chest item with 432 durability. It is repaired with phantom membrane, and it can be enchanted only with books on an anvil.

| Property | Value |
| --- | --- |
| Id | `minecraft:elytra` |
| Stack size | 1 (any item with durability) |
| Durability | 432 |
| Rarity | Epic (name shown in light purple) |
| Equip slot | Chest; equip sound `item.armor.equip_elytra`; drawn with the `elytra` equipment model |
| Gliding | The `glider` component (an empty marker) is what makes an item a glider |
| Damage when the wearer is hurt | None. Unlike armor, the elytra does not lose durability when its wearer takes damage |
| Armor points | 0 |
| Repair item | Phantom membrane; each one on an anvil restores 1/4 of max durability (108) |
| Enchanting table | Not possible: the item has no `enchantable` component |

Enchantments, through an anvil with books:

| Enchantment | Max level | Allowed through tag |
| --- | --- | --- |
| Unbreaking | III | `enchantable/durability` |
| Mending | I | `enchantable/durability` |
| Curse of Binding | I | `enchantable/equippable` |
| Curse of Vanishing | I | `enchantable/vanishing` |

## Gliding state

A player starts gliding by pressing jump in mid-air while wearing a glider that is not about to break. Gliding stops on the first tick those conditions no longer hold.

An entity **can glide** when all of these hold:

- It is not on the ground.
- It is not riding anything.
- It does not have Levitation.
- An item in one of its equipment slots has the `glider` component, that item's `equippable` slot is the slot it sits in, and its next point of damage would not break it. An elytra with 1 durability left cannot be used.

**Start (player only):** the jump key is pressed while the player is airborne and not on a ladder or vine. The game then checks that the player is not already gliding, can glide and is not in water or lava.

**Stop:** the server checks every tick. Gliding ends as soon as the entity can no longer glide: it lands, mounts something, gets Levitation, or the elytra comes off or wears down to 1 durability.

## Flight physics

While gliding, the entity's velocity is updated once per tick in five steps, then it moves by that velocity. Pitching down trades height for horizontal speed. Pitching up trades speed for lift. The velocity always turns toward where the entity looks.

**Inputs, read at the start of the tick:**

| Symbol | Meaning |
| --- | --- |
| v | Velocity in blocks per tick, updated step by step below |
| L | Look direction (unit vector); L\_h is its horizontal length |
| θ | Pitch in radians, positive when looking down |
| V\_h | Horizontal speed of v before step 1 |
| g | Gravity: the `gravity` attribute, 0.08 by default. With Slow Falling and v\_y ≤ 0 it is min(g, 0.01) |
| c | cos²(θ) |

**Steps:**

1. **Gravity, reduced by lift:** v\_y += g · (−1 + 0.75 c). Looking level cancels 75% of gravity; looking straight down cancels none.
2. **Falling turns into forward speed** (only if v\_y < 0 and L\_h > 0): d = −0.1 · v\_y · c, then v\_x += L\_x · d / L\_h, v\_y += d, v\_z += L\_z · d / L\_h.
3. **Climbing costs speed** (only if θ < 0, looking up, and L\_h > 0): e = 0.04 · V\_h · (−sin θ), then v\_x −= L\_x · e / L\_h, v\_y += 3.2 e, v\_z −= L\_z · e / L\_h.
4. **Turn toward the look direction** (only if L\_h > 0): v\_x += 0.1 · (L\_x / L\_h · V\_h − v\_x), and the same for z.
5. **Drag:** v\_x ×= 0.99, v\_y ×= 0.98, v\_z ×= 0.99.

**Other rules:**

- Touching a ladder or vine ends gliding at once. That tick uses normal air movement.
- **Fall distance:** each tick while gliding, if v\_y > −0.5 and the fall distance is above 1, the fall distance is reset to 1. A gentle landing therefore does little or no fall damage.

## Wear and collision damage

Gliding costs 1 durability per second, so a new elytra lasts 431 seconds (7 min 11 s) of gliding before it stops working, without Unbreaking.

- **Wear timing:** gliding ticks are counted from the start of a glide. On every 20th tick the server takes 1 durability from the glider. If more than one equipment slot holds a usable glider, one of them is picked at random.
- **Unbreaking** works as on any item: each point of wear can be ignored with chance level / (level + 1). Unbreaking III makes an elytra last 4 times as long on average.
- **Broken state:** an elytra stops working at 1 durability and is never destroyed by gliding.
- **Game event:** each wear tick also emits the `elytra_glide` game event, which sculk sensors can detect.

**Flying into a wall.** After each move, if the entity hit something horizontally:

```latex
\text{damage} = 10 \cdot (V_\text{h,before} - V_\text{h,after}) - 3
```

V\_h is horizontal speed in blocks per tick, before and after the move. Damage is dealt only when the result is above 0, from the `fly_into_wall` damage type, with the fall damage sound for that amount. Only the server applies it.

## Firework rocket boost

Using a firework rocket while gliding attaches it to the player. Each tick it pulls the player's velocity toward 1.5 blocks per tick along the look direction, for 20 to 51 ticks depending on the rocket.

1. **Use:** only while gliding. One rocket is used up (not in Creative) and the item-used statistic counts it. Any leads the player holds break, with the lead break sound.
2. **Lifetime:** 10 · (1 + flight duration) + random 0..5 + random 0..6 ticks. Flight duration 1, 2 or 3 (the gunpowder count) gives 20–31, 30–41 or 40–51 ticks.
3. **Boost, every tick while attached and the player is gliding:** with L the look vector and v the player's velocity:

```latex
v \leftarrow v + 0.1\,L + 0.5\,(1.5\,L - v)
```

The boost is applied in addition to the flight physics, which still run every tick.

## Leather armor dyeing (vanilla)

A dyeable item stores one colour in its `dyed_color` component. Crafting it with dyes mixes the new dyes with the stored colour, and a water cauldron washes the colour off.

**Which items:** dyeing is set up per item. There is no `dyeable` tag. Each dyeable item has its own `crafting_dye` recipe, and its model and equipment layers read the stored colour. In 26.3 that is six items: the four leather armor pieces, leather horse armor and wolf armor.

| Part | Data | Example (leather chestplate) |
| --- | --- | --- |
| Recipe | `recipe/<item>_dyed.json`, type `crafting_dye`, `target` = the item, `dye` = `#minecraft:dyes`, group `dyed_armor` | `leather_chestplate_dyed.json` |
| Item model | a `minecraft:dye` tint with a default for undyed items | default −6265536 = #A06540 (leather brown) |
| Worn model | the equipment layer has `dyeable` with `color_when_undyed`; a second, untinted overlay layer keeps buttons and stitching uncoloured | `equipment/leather.json`, textures `leather` + `leather_overlay` |
| Washing | the item is in `#minecraft:cauldron_can_remove_dye` |  |

**Recipe match:** shapeless, any grid size. It needs at least 2 items: exactly one target item plus one or more dye items (items in `#minecraft:dyes` that have the `dye` component), and nothing else.

**Colour mixing.** Collect colours: the item's stored colour if it has one, then each dye's diffuse colour. For n colours with channels (rᵢ, gᵢ, bᵢ):

```latex
\bar r = \left\lfloor \tfrac{\sum r_i}{n} \right\rfloor,\; \bar g = \left\lfloor \tfrac{\sum g_i}{n} \right\rfloor,\; \bar b = \left\lfloor \tfrac{\sum b_i}{n} \right\rfloor, \qquad M = \frac{\sum \max(r_i, g_i, b_i)}{n}, \qquad m = \max(\bar r, \bar g, \bar b)
```

```latex
(R, G, B) = \left( \left\lfloor \frac{\bar r \cdot M}{m} \right\rfloor,\; \left\lfloor \frac{\bar g \cdot M}{m} \right\rfloor,\; \left\lfloor \frac{\bar b \cdot M}{m} \right\rfloor \right)
```

The average keeps the hue, and the rescale by M / m stops mixing from turning everything grey. The result replaces the stored colour, and the output is a single item.

Dye diffuse colours:

| Dye | Colour | Dye | Colour |
| --- | --- | --- | --- |
| White | #F9FFFE | Gray | #474F52 |
| Orange | #F9801D | Light gray | #9D9D97 |
| Magenta | #C74EBD | Cyan | #169C9C |
| Light blue | #3AB3DA | Purple | #8932B8 |
| Yellow | #FED83D | Blue | #3C44AA |
| Lime | #80C71F | Brown | #835432 |
| Pink | #F38BAA | Green | #5E7C16 |
| Red | #B02E26 | Black | #1D1D21 |

**Washing:** using a dyed item in this tag on a water cauldron removes its `dyed_color` component and lowers the water level by one.

## Addition: dyeable elytra

The elytra is dyed exactly like leather armor. It uses the same recipe type, the same colour mixing and the same cauldron washing, so the leather rules above apply unchanged. An undyed elytra looks as it does in vanilla.

| Part | Change |
| --- | --- |
| Recipe | New `recipe/elytra_dyed.json`: type `crafting_dye`, `target` `minecraft:elytra`, `dye` `#minecraft:dyes`, group `dyed_armor`, result `minecraft:elytra` |
| Washing | Add `minecraft:elytra` to `#minecraft:cauldron_can_remove_dye` |
| Item model | Add a `minecraft:dye` tint to both the normal and the broken elytra models. Undyed means no tint (white, #FFFFFF), so the vanilla look is kept |
| Worn model | The `wings` layer in `equipment/elytra.json` gets `dyeable` with `color_when_undyed` white |
| Textures | The elytra texture must be redrawn as a light greyscale base so that tints come out as their own colour. Details that should keep their colour (none in vanilla) would go on a second, untinted layer, as leather's overlay does |

**Rules carried over from leather:**

- Dyeing keeps every other component of the item: durability, enchantments, custom name, and the trim from the next section.
- A broken elytra (1 durability) can still be dyed and washed.
- The result is always a single elytra.

**Decision needed: cape textures.** The vanilla `wings` layer has `use_player_texture: true`, so a player with a cape that comes with its own elytra texture shows that texture instead. Either the dye tints that texture too, or the cape texture is shown untinted and the dye only shows on players without one. This spec does not choose.

## Armor trims

A trim is a pattern plus a material, stored in the item's `trim` component and applied on a smithing table. In vanilla 26.3 only items in `#minecraft:trimmable_armor` (helmets, chestplates, leggings and boots) accept one. The addition adds the elytra.

**Vanilla rules:**

| Part | Rule |
| --- | --- |
| Recipe | 18 `smithing_trim` recipes, one per pattern: `template` = that pattern's smithing template, `base` = `#minecraft:trimmable_armor`, `addition` = `#minecraft:trim_materials` |
| Patterns | 18: bolt, coast, dune, eye, flow, host, raiser, rib, sentry, shaper, silence, snout, spire, tide, vex, ward, wayfinder, wild. Each has an `asset_id` and a `decal` flag (false for all 18) |
| Materials | 11 items: amethyst shard, copper ingot, diamond, emerald, gold ingot, iron ingot, lapis lazuli, netherite ingot, quartz, redstone, resin brick. The item's `provides_trim_material` component names the material; the material gives a text colour and a `palette_id` |
| Result | A single copy of the base item, with `trim` = {material, pattern}. Every other component is kept, dye colour included |
| Same trim | If the base already has exactly that trim, there is no result |
| Cost | One template, one base and one material item are used up |
| Worn model | Each pattern has a greyscale texture per equipment layer type (`trims/entity/humanoid/<pattern>`, `trims/entity/humanoid_leggings/<pattern>`). Its palette is `trim_base`, recoloured by the material's palette, and drawn over the armor layers |
| Item model | One overlay per armor type (`trims/items/<type>_trim`), recoloured per material, chosen by a `select` on the trim material |

A trim is drawn on top of the dye: on leather armor the tinted leather layer comes first and the trim over it.

**Addition: trims on elytra.**

| Part | Change |
| --- | --- |
| Recipe base | Add `minecraft:elytra` to `#minecraft:trimmable_armor`. No new recipes are needed, since all 18 use the tag |
| Worn model | New layer type textures `trims/entity/wings/<pattern>` for all 18 patterns, drawn to the elytra's UV layout with the `trim_base` palette. The trim layer is drawn on the `wings` layer, above the dye tint |
| Item model | New overlay `trims/items/elytra_trim`, and a `select` on trim material in `items/elytra.json` for both the normal and the broken model |
| Everything else | As vanilla: same materials, same palettes, same same-trim rule, same cost |

Adding the elytra to `trimmable_armor` also affects anything else that reads that tag, such as the smithing table's slot filter. That is wanted here.

## Gaps

The additions are set out as data and rules. The textures they need are not drawn yet, and the cape question is still open.

- **Art:** a greyscale elytra texture that tints well, 18 wings trim textures and one item trim overlay.
- **Cape textures:** whether dye and trims show on a player's cape-provided elytra texture (see the dyeable elytra section).
- **Not specified:** exactly which jump-key presses count on the client (for example a key held down since leaving the ground) and how a rocket's firework stars damage the player when it explodes. The elytra's look on mobs and armor stands is also left out.
