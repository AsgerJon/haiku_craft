# Minecraft 26.3 potion spec

Dec 6, 2026 · @Asger

## Overview

Version 26.3 has 46 potion types: 4 with no effect (water, mundane, thick, awkward) and 42 that carry effects. A potion item is a form plus a potion type. There are four forms: drinkable potion, splash potion, lingering potion and tipped arrow.

- **Potion type** is a fixed list of effect instances. Each instance has an effect, a duration in ticks (20 per second) and an amplifier (0 = level I).
- **Variants** of a type share a name and differ in duration or level: base, long (longer, same level) and strong (higher level, shorter).
- **Form** changes how the effects reach a target and scales their duration (see Forms).
- **Custom potions** can also carry extra effects, a custom colour and a custom name on top of the type. Commands and loot use this; brewing never does.

## Potion table

All 42 effect potions as registered in 26.3, with drinkable durations. Long variants run 8:00 or 4:00 and strong variants trade duration for one level. Durations are given as m:ss and in ticks.

| Registry id | Effects | Duration |
| --- | --- | --- |
| `night_vision` | Night Vision I | 3:00 (3600) |
| `long_night_vision` | Night Vision I | 8:00 (9600) |
| `invisibility` | Invisibility I | 3:00 (3600) |
| `long_invisibility` | Invisibility I | 8:00 (9600) |
| `leaping` | Jump Boost I | 3:00 (3600) |
| `long_leaping` | Jump Boost I | 8:00 (9600) |
| `strong_leaping` | Jump Boost II | 1:30 (1800) |
| `fire_resistance` | Fire Resistance I | 3:00 (3600) |
| `long_fire_resistance` | Fire Resistance I | 8:00 (9600) |
| `swiftness` | Speed I | 3:00 (3600) |
| `long_swiftness` | Speed I | 8:00 (9600) |
| `strong_swiftness` | Speed II | 1:30 (1800) |
| `slowness` | Slowness I | 1:30 (1800) |
| `long_slowness` | Slowness I | 4:00 (4800) |
| `strong_slowness` | Slowness IV | 0:20 (400) |
| `turtle_master` | Slowness IV + Resistance III | 0:20 (400) |
| `long_turtle_master` | Slowness IV + Resistance III | 0:40 (800) |
| `strong_turtle_master` | Slowness VI + Resistance IV | 0:20 (400) |
| `water_breathing` | Water Breathing I | 3:00 (3600) |
| `long_water_breathing` | Water Breathing I | 8:00 (9600) |
| `healing` | Instant Health I | instant |
| `strong_healing` | Instant Health II | instant |
| `harming` | Instant Damage I | instant |
| `strong_harming` | Instant Damage II | instant |
| `poison` | Poison I | 0:45 (900) |
| `long_poison` | Poison I | 1:30 (1800) |
| `strong_poison` | Poison II | 0:21.6 (432) |
| `regeneration` | Regeneration I | 0:45 (900) |
| `long_regeneration` | Regeneration I | 1:30 (1800) |
| `strong_regeneration` | Regeneration II | 0:22.5 (450) |
| `strength` | Strength I | 3:00 (3600) |
| `long_strength` | Strength I | 8:00 (9600) |
| `strong_strength` | Strength II | 1:30 (1800) |
| `weakness` | Weakness I | 1:30 (1800) |
| `long_weakness` | Weakness I | 4:00 (4800) |
| `luck` | Luck I | 5:00 (6000) |
| `slow_falling` | Slow Falling I | 1:30 (1800) |
| `long_slow_falling` | Slow Falling I | 4:00 (4800) |
| `wind_charged` | Wind Charged I | 3:00 (3600) |
| `weaving` | Weaving I | 3:00 (3600) |
| `oozing` | Oozing I | 3:00 (3600) |
| `infested` | Infested I | 3:00 (3600) |

The four base potions `water`, `mundane`, `thick` and `awkward` carry no effects. Instant effects are registered with a duration of 1 tick and apply once.

## Brewing

Every brewed effect potion comes from awkward potion, except weakness, which is brewed straight from water. All 279 brewing recipes are data files in the jar (`recipe/brewing/`). 63 of them change the potion type, each defined once per form (63 × 3 = 189), and 90 change the form.

&#91;embedded content: brewing graph · 279 recipes\]

The 11 ingredients besides redstone that turn water into mundane potion are blaze powder, breeze rod, cobweb, ghast tear, glistering melon slice, magma cream, rabbit's foot, slime block, spider eye, stone and sugar. Luck has no brewing recipe at all, so it cannot be made into splash or lingering potions by brewing. Strong swiftness and strong leaping have no corruption recipe.

## Brewing stand

A brew takes 400 ticks (20 seconds) and uses one fuel charge. One blaze powder gives 20 charges. Fuel is data-driven: any item with the `brewing_fuel` component works, and in 26.3 only blaze powder has it. Its uses and speed come from `context_int_provider/brewing/uses_default` (20) and `context_float_provider/brewing/speed_default` (1.0).

| Slot | Holds | Hopper access |
| --- | --- | --- |
| 0, 1, 2 | Bottles (potions, splash, lingering, glass bottles) | inserted from the sides, extracted from below |
| 3 | Ingredient | inserted from above, extracted from below |
| 4 | Fuel | inserted from the sides |

**Each tick:**

1. If the charge count is 0 and slot 4 holds fuel, take one fuel item and set charges to its uses (20). Its crafting remainder, if any, takes its place or drops.
2. The stand can brew when slot 3 holds a brewing ingredient and at least one bottle slot has a recipe for (bottle, ingredient).
3. While a brew runs, the timer counts down by 1. The brew is cancelled, with the timer reset to 0, if it stops being brewable or the ingredient changes to a different item.
4. When nothing is brewing, the stand can brew and a charge is left: use one charge, set the timer to ceil(400 / speed), and remember the ingredient.
5. When the timer reaches 0, every bottle slot with a matching recipe is replaced by the recipe output. One ingredient is used up. Its crafting remainder fills slot 3 if that is now empty, and otherwise drops on top of the stand.

Bottle slots without a matching recipe are left as they are, so one brew can upgrade a mix of bottles.

## Forms

The four forms share the same potion types. They differ in a duration scale (the item's `potion_duration_scale` component) and in how the potion reaches a target.

| Form | Duration scale | 3:00 potion lasts | Instant effect strength | Reaches |
| --- | --- | --- | --- | --- |
| Potion (drink) | 1 | 3:00 | full | the drinker |
| Splash potion | 1 × proximity | up to 3:00 | proximity | every living entity near the impact |
| Lingering potion | 0.25 | 0:45 per application | half | entities standing in the cloud |
| Tipped arrow | 0.125 | 0:22.5 | full | the entity the arrow hurts |

A scaled duration is max(floor(duration × scale), 1) ticks. Infinite durations stay infinite.

**Splash potion.** On impact, every living entity whose box lies within a 4 × 2 × 4 block expansion of the potion's box is checked. Entities that are not affected by potions are skipped.

```latex
p = 1 - \frac{\sqrt{d^2}}{4}, \quad d^2 < 16 \qquad t = \lfloor p \cdot t_\text{potion} \cdot s + 0.5 \rfloor
```

- d is the distance between the potion's box and the target's box, so a direct hit has p = 1.
- An effect whose scaled duration t is 20 ticks or less is not applied.
- Instant effects (healing, harming) apply once with strength p.

**Lingering potion.** On impact it leaves an area effect cloud and applies nothing itself.

| Cloud property | Value |
| --- | --- |
| Starting radius | 3.0 blocks (6 wide, 0.5 tall) |
| Wait before first use | 10 ticks |
| Lifetime after waiting | 600 ticks (30 s) |
| Radius over time | shrinks by 3 / 600 = 0.005 blocks per tick |
| Radius per use | shrinks by 0.5 each time it affects an entity |
| Removed when | the radius falls below 0.5, or the lifetime runs out |
| Check interval | every 5 ticks, entities whose horizontal distance is within the radius |
| Same entity again | after 20 ticks |

Each use applies every effect at scale 0.25. Instant effects apply at strength 0.5.

**Tipped arrow.** When the arrow hurts a living entity, every effect is applied at scale 0.125.

## Effect application

A new effect on an entity that already has the same effect is merged by level first, then by duration. A weaker but longer effect is kept underneath as a hidden effect.

| Incoming vs current | Result |
| --- | --- |
| Higher level | Incoming replaces current. If current would have outlasted it, current is kept as the hidden effect |
| Same level, longer | Duration is extended to the incoming one |
| Same level, shorter or equal | No change |
| Lower level, longer | Incoming is merged into the hidden effect, using the same rules |
| Lower level, shorter | No change |

When the active effect runs out, the hidden effect takes its place with whatever time it has left.

- **Instant effects** (Instant Health, Instant Damage) apply once instead of being stored: at strength 1 when drunk, p for splash and 0.5 from a cloud. A tipped arrow adds them as an ordinary 1-tick effect, which also acts once.
- **Colour.** A potion's colour is its custom colour if it has one. Otherwise it is the average of its visible effects' colours, each weighted by level (amplifier + 1). A potion with no visible effects uses the fixed base colour.

## Gaps

This spec covers the potions themselves, not what each effect does once applied. For example, it does not say how much Instant Health heals per level or how fast Poison deals damage.

- **Throwing.** The throw speed and arc of splash and lingering potions are not covered.
- **Brewing reagents.** The `brewing_reagents` property set that decides what slot 3 accepts is built from the recipes. It is not listed separately.
- **Ominous bottle and suspicious stew.** These carry effects but are not potions, so they are not covered.
