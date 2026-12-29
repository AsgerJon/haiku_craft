# Haiku Craft v1 coverage

One row per item of the v1 scope, expanded to the spec subsections it
names. Labels are the scope labels (MUST, SHOULD, DEFER; APPROX where
the scope or a decision says so; Reference only for section 14 and the
spec's summaries). Owner "-" means no crate builds it: the row is DEFER
or Reference only, or its consumer is absent (the R number points to
section 12 of [architecture.md](architecture.md)). Waves: W1 core and
content, W2 world and items, W3 gen and player, W4 mobs and save, W5
render and game, W6 haiku_craft, W7 the work after v1. A row with several
owners is done when
every owner's gate passes; its wave is the latest of theirs. Every
owned SHOULD row has its pre-approved contract members, with the same
owners, in section 3.12 of architecture.md (R51). Status (R66): an
owned row is `pending` until its implementers set it to `done` when the
crate gates pass; DEFER rows are `deferred`; Reference-only rows and
rows with owner "-" are `n/a`. The table is complete when no row is
`pending`.

> **2026-12-01, user ruling:** every DEFER family is lifted (R360), and the
> wave order below (W1 to W6) is set aside. Work follows dependencies. A row
> marked DEFER is planned work now.

## Section 1: world, time, weather, light

| Spec sections | Scope label | Owning crate | Wave | Status |
|---|---|---|---|---|
| 1.1.1, 1.1.2 (Overworld limits; Nether, End heights as data) | MUST | haiku_core | W1 | done |
| 1.1.3 (chunks, sections, random ticks) | MUST | haiku_world | W2 | done |
| 1.2.1 (Overworld) | MUST | haiku_core | W1 | done |
| 1.4.1, 1.4.2, 1.4.3, 1.4.5 (clock, day and night, keyframes) | MUST | haiku_world | W2 | done |
| 1.4.4 (villager schedule; R574) | MUST | haiku_content, haiku_mobs | W7 | pending |
| 1.5.1 to 1.5.5 (weather, snow, ice, rain on fire) | MUST | haiku_world | W2 | done |
| 1.5.6 (thunder and lightning; mobs pick the target, R28, R53) | MUST | haiku_world, haiku_mobs | W4 | pending |
| 1.6.1, 1.6.3, 1.6.4 (who can sleep, beds and respawn, dark enough to sleep) | MUST | haiku_player | W3 | pending |
| 1.6.2 (night skip: `World::skip_night`, section 5 step 4; R53) | MUST | haiku_player, haiku_world, haiku_game | W5 | pending |
| 1.7.1 to 1.7.3 (light, all) | MUST | haiku_world | W2 | done |
| 1.8.1 (Overworld sky) | MUST | haiku_render | W5 | pending |
| 1.8.2 (moon phases) | MUST | haiku_world | W2 | done |
| 1.10.1 (seed and the default world) | MUST | haiku_game | W5 | pending |
| 1.10.5 (game rules relevant to world creation) | MUST | haiku_world | W2 | done |
| 1.9 (world border, simple clamp) | SHOULD | haiku_content, haiku_world, haiku_player, haiku_save, haiku_game | W5 | pending |
| 1.11 (interactions summary; its rules are owned by the rows they summarize, R62) | Reference only | - | - | n/a |
| 1.2.2 (the Nether); 1.3.1 to 1.3.5 (Nether Portal travel, R249) | MUST (user request, R249) | haiku_core, haiku_content, haiku_world, haiku_gen, haiku_save, haiku_game, haiku_render | W6 | done |
| 1.2.3 to 1.2.5; 1.3.6, 1.3.7; 1.8.3, 1.8.4; 1.10.2 to 1.10.4 and 2.1.2 (presets; R43; superflat with two presets built by R665) | DEFER | - | - | deferred |

## Section 2: terrain generation

| Spec sections | Scope label | Owning crate | Wave | Status |
|---|---|---|---|---|
| 2.1.1 (Overworld frame) | MUST | haiku_gen | W3 | pending |
| 2.2.1, 2.2.2, 2.3.1 to 2.3.3 (terrain shaping, noise; 2.2 feeds 2.3, R43) | MUST (APPROX noise) | haiku_gen | W3 | pending |
| 2.4 (sea level, water, lava, aquifers) | MUST | haiku_gen | W3 | pending |
| 2.5.1 to 2.5.4 (biome selection, v1 subset of 14, R7) | MUST | haiku_gen | W3 | pending |
| 2.6.1, 2.6.2 (biome data, v1 subset) | MUST | haiku_content | W1 | done |
| 2.6.3 (features common to every biome) | MUST | haiku_gen | W3 | pending |
| 2.7.1, 2.7.2 (surface rules for the subset) | MUST | haiku_gen | W3 | pending |
| 2.8.1 to 2.8.4 (full ore table, large veins) | MUST | haiku_gen | W3 | pending |
| 2.9.1 (noise caves) | MUST (APPROX) | haiku_gen | W3 | pending |
| 2.10.1 to 2.10.4 (grass, flowers, plants, mushrooms, trees) | MUST (APPROX allowed) | haiku_gen | W3 | pending |
| 2.12 (placement order) | MUST | haiku_gen | W3 | pending |
| 2.9.2 (ravines, carvers); 2.10.5 (lakes, springs, disks, boulders); 2.11 (underground features) | SHOULD | haiku_gen | W3 | pending |
| 2.13 (Nether generation, R249) | MUST (user request, R249) | haiku_gen | W6 | done |
| 2.13 (End generation) | DEFER | - | - | deferred |

## Section 3: generated structures

| Spec sections | Scope label | Owning crate | Wave | Status |
|---|---|---|---|---|
| 3.1 to 3.19 (all structures) | LIFTED (user request, the structure deferral is lifted; each structure is planned in its own unit, and rows that need mobs, villagers, or the End stay DEFER) | haiku_gen, haiku_world, haiku_content | W6 | in progress |

## Section 4: blocks

| Spec sections | Scope label | Owning crate | Wave | Status |
|---|---|---|---|---|
| 4.1.1 (hardness and mining progress) | MUST | haiku_player | W3 | pending |
| 4.1.2, 4.1.3, 4.1.5, 4.1.6 (tiers, drops, flammability, light) | MUST | haiku_content | W1 | done |
| 4.1.4 (push reaction, data only, R6) | MUST | - | - | n/a |
| 4.1.7 to 4.1.9 (gravity, random ticks, waterlogging) | MUST | haiku_world | W2 | done |
| 4.2 (state property system, generic) | MUST | haiku_content | W1 | done |
| 4.3 (cubes, slabs, stairs, snow, carpets, plants, ladders, fences, walls) | MUST | haiku_content | W1 | done |
| 4.4.1 to 4.4.12 catalog data (4.4.5 wood families without the SHOULD blocks below); 4.4.13 (crafting table, furnace family); 4.4.14 (bookshelf; ladder, cobweb, TNT, R43); 4.4.16 (bedrock) | MUST | haiku_content | W1 | done |
| 4.4.3, 4.4.7, 4.4.10 behaviour (spread, plant and crop growth, oxidation by random tick) | MUST | haiku_world | W2 | done |
| 4.4.6 behaviour (leaf decay) | MUST | haiku_world | W2 | done |
| 4.4.6 behaviour (saplings grow into trees by random tick and bone meal; the section 5 step 13 route; R52, R53) | MUST | haiku_world, haiku_gen, haiku_game | W5 | pending |
| 4.6.1 to 4.6.3 (tags, as data) | MUST | haiku_content | W1 | done |
| 4.5 (interactive behaviours summary; its rules are owned by the rows they summarize, R62) | Reference only | - | - | n/a |
| 4.4.5 (doors, trapdoors, buttons, pressure plates); 4.4.10 (anvil, with 7.7) | SHOULD | haiku_content, haiku_world, haiku_player, haiku_mobs, haiku_render | W5 | pending |
| 4.4.13 (other stations); 4.4.14 (other decorative); 4.4.15; 4.4.16 (technical); signs, banners, flower pots, item frames, sculk (its spreading built by R679 and R680), copper bulbs, crafter, vault, trial spawner, redstone, pistons, hoppers, rails; 4.7 (read only, R62) | DEFER | - | - | deferred |

## Section 5: fluids, fire, explosions

| Spec sections | Scope label | Owning crate | Wave | Status |
|---|---|---|---|---|
| 5.1 (world rules of the section) | MUST | haiku_world | W2 | done |
| 5.2.1 to 5.2.6 (fluids) | MUST | haiku_world | W2 | done |
| 5.2.7 (fluid push on entities) | MUST | haiku_player | W3 | pending |
| 5.3.1 to 5.3.4 (movement in water and lava, drowning, air) | MUST | haiku_player | W3 | pending |
| 5.4.1, 5.4.2 (what falls, when) | MUST | haiku_world | W2 | done |
| 5.4.3, 5.4.4 (falling block damage, landing) | MUST | haiku_mobs | W4 | pending |
| 5.5.1 to 5.5.3, 5.5.5 (ordinary fire, extinguishing) | MUST | haiku_world | W2 | done |
| 5.5.4 (burning creatures) | MUST | haiku_player | W3 | pending |
| 5.6.1; 5.6.2 steps 1, 2, 4, 5; 5.6.3 (explosion rays and block effects) | MUST | haiku_world | W2 | done |
| 5.6.2 step 3 (explosion damage to entities); 5.6.4 (TNT) | MUST | haiku_mobs | W4 | pending |
| 5.13.2 (ice and frosted ice) | MUST | haiku_world | W2 | done |
| 5.13.3 (powder snow) | MUST | haiku_player | W3 | pending |
| 5.13.5 (magma block and soul sand) | MUST | haiku_player | W3 | pending |
| 5.3.5 (bubble columns); 5.13.1 (sponge); 5.13.4 (cauldrons, campfires) | SHOULD | haiku_content, haiku_world, haiku_player, haiku_mobs, haiku_render | W5 | pending |
| 5.7 to 5.12 (signals, pistons, dispensers, hoppers, rails) | LIFTED (user request); built in R300 to R311 with gaps stated in each row (sculk, lightning, targets, geysers, doors, and the entity-driven parts not yet wired) | haiku_world, haiku_game, haiku_content, haiku_items, haiku_player | W6 | in progress |
| 5.13.6; 5.14 (read only) | DEFER | - | - | deferred |

## Section 6: items

| Spec sections | Scope label | Owning crate | Wave | Status |
|---|---|---|---|---|
| 6.1.1, 6.1.2 (stacks, stack sizes) | MUST | haiku_items | W2 | done |
| 6.1.3, 6.1.5 to 6.1.9 (rarity, protections, cooldowns, leftovers, tooltips, fuel) | MUST | haiku_content | W1 | done |
| 6.1.4 (enchantability, data only, R6) | MUST | - | - | n/a |
| 6.2.1 to 6.2.4 (tool materials, tiers, mining speed) | MUST | haiku_content | W1 | done |
| 6.2.5, 6.2.6, 6.2.7 (secondary actions, shears, flint and steel, buckets) | MUST | haiku_player | W3 | pending |
| 6.3.1 to 6.3.4, 6.3.8 (weapon damage and speed) | MUST | haiku_content | W1 | done |
| 6.4 (shield) | MUST | haiku_player | W3 | pending |
| 6.5.1 to 6.5.4 (armor slots, formula, material table, durability; R53) | MUST | haiku_content, haiku_items | W2 | done |
| 6.6.1, 6.6.2 (bow, arrows) | MUST | haiku_player | W3 | pending |
| 6.8.1, 6.8.2, 6.8.4 (hunger basics, eating, food effects) | MUST | haiku_player | W3 | pending |
| 6.8.3 (food table) | MUST | haiku_content | W1 | done |
| 6.8.5 (villager food values; R575) | MUST | haiku_content, haiku_mobs | W7 | pending |
| 6.11 (other items MUST systems use) | MUST | haiku_content | W1 | done |
| 6.3.5 (spears); 6.3.6 (mace) | SHOULD | haiku_content, haiku_player, haiku_render | W5 | pending |
| 6.3.7; 6.5.5, 6.5.6; 6.6.3, 6.6.4; 6.7; 6.9; 6.10 | DEFER | - | - | deferred |

## Section 7: crafting and processing

| Spec sections | Scope label | Owning crate | Wave | Status |
|---|---|---|---|---|
| 7.1 (conventions, item groups) | MUST | haiku_content | W1 | done |
| 7.2.1 (grids and matching rules) | MUST | haiku_items | W2 | done |
| 7.2.2, 7.2.3 (tools, armor, building and common recipes) | MUST | haiku_content | W1 | done |
| 7.4.1, 7.4.4 (furnace, blast furnace, smoker behaviour) | MUST | haiku_items | W2 | done |
| 7.4.2, 7.4.3 (fuel values, smelting recipes) | MUST | haiku_content | W1 | done |
| 7.7.1 to 7.7.3 (anvil combining and repairing) | SHOULD | haiku_items, haiku_player, haiku_game | W5 | pending |
| 7.9 (enchanting table, bookshelf power, offers, purchase; enchantments R330 to R335) | LIFTED (user request); built with the effects listed as gaps in R335 | haiku_items, haiku_game, haiku_player | W6 | in progress |
| 7.2.4; 7.3; 7.4.4 (campfire); 7.5; 7.6; 7.7 (renaming); 7.8; 7.10; 7.11, 7.12; 7.13 (read only) | DEFER | - | - | deferred |

## Section 8: creatures and entities

| Spec sections | Scope label | Owning crate | Wave | Status |
|---|---|---|---|---|
| 8.1.1 to 8.1.4 (foundations) | MUST | haiku_mobs | W4 | pending |
| 8.2.1 to 8.2.5, 8.2.11 (natural spawning rules, entity cramming; R8, R49) | MUST | haiku_mobs | W4 | pending |
| 8.2.10 (spawn eggs: item, player use, summon, section 5 step 10 route; R9, R53, R67) | MUST | haiku_content, haiku_player, haiku_mobs, haiku_game | W5 | pending |
| 8.2.6 (structure-bound lists, no v1 structures, R16) | MUST | - | - | n/a |
| 8.2.7 (spawning at world creation) | MUST | haiku_mobs | W4 | pending |
| 8.2.8 (zombie reinforcements and leaders, R41) | MUST | haiku_mobs | W4 | pending |
| 8.2.9 (despawning) | MUST | haiku_mobs | W4 | pending |
| 8.3.1, 8.3.3, 8.3.5 (pig, cow, sheep, chicken, zombie, skeleton, creeper, spider) | MUST | haiku_mobs | W4 | pending |
| 8.4 (default variants only) | MUST | haiku_mobs | W4 | pending |
| 8.6.1 to 8.6.3 (drops and experience of v1 mobs) | MUST | haiku_mobs | W4 | pending |
| 8.10.1 to 8.10.3, 8.10.6, 8.10.7 (items, orbs, TNT, falling blocks, arrows, lightning) | MUST | haiku_mobs | W4 | pending |
| 8.3 and 8.9.1 (slime, squid, rabbit, bat, cave spider); 8.10.4 (boats) | SHOULD | haiku_content, haiku_player, haiku_mobs, haiku_game, haiku_render | W5 | pending |
| 8.2.8 (other spawners, their mobs are DEFER; R43); 8.3.4 and other creatures; 8.5; 8.7; 8.8; 8.9.2; 8.10.5; 8.10.8 to 8.10.12; 8.11 (read only) | DEFER | - | - | deferred |

## Section 9: the player

| Spec sections | Scope label | Owning crate | Wave | Status |
|---|---|---|---|---|
| 9.1.1 to 9.1.3 (attributes, poses, hurt timing) | MUST | haiku_player | W3 | pending |
| 9.2.1 to 9.2.4 (health, regeneration) | MUST | haiku_player | W3 | pending |
| 9.3.1 to 9.3.6 (hunger, saturation, exhaustion) | MUST | haiku_player | W3 | pending |
| 9.4 (air, drowning) | MUST | haiku_player | W3 | pending |
| 9.5 (falling) | MUST | haiku_player | W3 | pending |
| 9.6.1 (gaits, creative flight) | MUST | haiku_player | W3 | pending |
| 9.6.2 (movement checks, network only, R19) | MUST | - | - | n/a |
| 9.7.1, 9.7.4, 9.7.5 (levels and points, death loss, xp command data) | MUST | haiku_player | W3 | pending |
| 9.7.3 (experience orbs; R53) | MUST | haiku_player, haiku_mobs | W4 | pending |
| 9.7.2 (level-up sound, no audio, R19) | MUST | - | - | n/a |
| 9.8.1, 9.8.2, 9.8.4 (bed types, conditions to sleep, spawn points) | MUST | haiku_player | W3 | pending |
| 9.8.3 (sleeping and skipping the night; R53) | MUST | haiku_player, haiku_world, haiku_game | W5 | pending |
| 9.9.1 to 9.9.3 (death, respawn, keep-inventory rule) | MUST | haiku_player | W3 | pending |
| 9.10 (game modes) | MUST | haiku_player | W3 | pending |
| 9.11 (difficulty) | MUST | haiku_world | W2 | done |
| 9.12.1 to 9.12.7 (game rules v1 features use) | MUST | haiku_world | W2 | done |
| 9.13.1 (seed, at level 0 in single-player) | MUST | haiku_game | W5 | pending |
| 9.13.2 (time, weather, gamemode, difficulty, gamerule, give, clear, kill, xp, tp, summon, say) | MUST | haiku_game | W5 | pending |
| 9.16 (reach, building permissions) | MUST | haiku_player | W3 | pending |
| 9.17 (worked examples, as required tests) | MUST | haiku_player | W3 | pending |
| 9.13.2 (setblock, fill, effect) | SHOULD | haiku_game | W5 | pending |
| 9.13.1 (help, list, msg, teammsg, me, trigger, version; R63); 9.13.2 (every command outside the MUST subset and the SHOULD row; R63) | DEFER | - | - | deferred |
| 9.9.4 (hardcore); respawn anchors; 9.12 (DEFER categories); 9.13 (data, scoreboard); 9.13.3, 9.13.4 (level 3 and 4 commands, R14); 9.14; 9.15; 9.18 (read only, R62) | DEFER | - | - | deferred |

## Section 10: combat

| Spec sections | Scope label | Owning crate | Wave | Status |
|---|---|---|---|---|
| 10.1.1 to 10.1.3 (damage types of v1 sources; R37) | MUST | haiku_content | W1 | done |
| 10.2.1 to 10.2.4 (damage calculation) | MUST | haiku_player | W3 | pending |
| 10.3.1, 10.3.2, 10.3.4 (melee, attack cooldown) | MUST | haiku_player | W3 | pending |
| 10.4.1, 10.4.2 (knockback) | MUST | haiku_player | W3 | pending |
| 10.5 (shield) | MUST | haiku_player | W3 | pending |
| 10.6.1 (arrows) | MUST | haiku_mobs | W4 | pending |
| 10.6.2 (bow) | MUST | haiku_player | W3 | pending |
| 10.9.1 to 10.9.3 (effect mechanism; effects of v1 items, mobs, food) | MUST | haiku_player | W3 | pending |
| 10.3.3 (sweep, built in R671); 10.3.5 (mace smash, via 6.3.6, R26); 10.9.2 (other simple effects) | SHOULD | haiku_content, haiku_player, haiku_mobs, haiku_game, haiku_render | W5 | pending |
| 10.6.3; 10.6.4; 10.7; 10.8; 10.9.4; 10.10 to 10.12; 10.13 (read only) | DEFER | - | - | deferred |

## Section 11: saving and process

| Spec sections | Scope label | Owning crate | Wave | Status |
|---|---|---|---|---|
| 11.1 (version identifiers, 26.3 in save and title) | MUST | haiku_save, haiku_game | W5 | pending |
| 11.2.1, 11.2.2 (tick rate and work per tick, one process) | MUST | haiku_game | W5 | pending |
| 11.2.3, 11.2.4 (synchronization, latency and trust; network only, R19) | MUST | - | - | n/a |
| 11.4.1 (permission levels for commands) | MUST | haiku_game | W5 | pending |
| 11.4.2, 11.4.5 (operators, chat and command safeguards; conflict, R15) | MUST | - | - | n/a |
| 11.5.1, 11.5.2 (world layout, chunk storage, unload queue) | MUST | haiku_save | W4 | pending |
| 11.5.3 (autosave, manual save, the unload writes of 11.5.2 [L5266]; R47, R53) | MUST | haiku_save, haiku_game | W5 | pending |
| 11.5.5, 11.5.6 (own binary format, crash safety) | MUST | haiku_save | W4 | pending |
| 11.9 (edge cases that apply to v1) | MUST | haiku_save | W4 | pending |
| 11.3 (single-player options) | SHOULD | haiku_save, haiku_game | W5 | pending |
| 11.5.4 (spawn protection; never applies without operators, R15, R60) | SHOULD | - | - | n/a |
| 11.2.5, 11.2.6; networking; 11.3 (server settings); 11.4.3, 11.4.4, 11.4.6 (whitelist, bans, remote admin); 11.6; 11.7; 11.8; 11.10 | DEFER | - | - | deferred |

## Section 12: user interface

| Spec sections | Scope label | Owning crate | Wave | Status |
|---|---|---|---|---|
| 12.1.1 to 12.1.4 (conventions, interface scale) | MUST | haiku_game | W5 | pending |
| 12.2.2 (title screen) | MUST | haiku_game | W5 | pending |
| 12.2.3 (select world) | MUST | haiku_game | W5 | pending |
| 12.2.4 (create world: seed, game mode, difficulty) | MUST | haiku_game | W5 | pending |
| 12.2.6 (loading) | MUST | haiku_game | W5 | pending |
| 12.3.1 (pause menu) | MUST | haiku_game | W5 | pending |
| 12.3.2 (death screen) | MUST | haiku_game | W5 | pending |
| 12.4 (inventory, crafting table, furnace, chest screens) | MUST | haiku_game | W5 | pending |
| 12.5.1 to 12.5.3, 12.5.4 (experience bar and level only), 12.5.5, 12.5.8, 12.5.9 (hotbar, item name, hearts, armor, hunger, air, XP bar, crosshair, attack indicator, chat, effect icons; R17, R43) | MUST | haiku_render | W5 | pending |
| 12.5.13 (nausea wobble, powder-snow freeze overlay, sleep darkening; R62) | MUST (APPROX) | haiku_render | W5 | pending |
| 12.7.1 to 12.7.3 (chat and command entry, command suggestions) | MUST | haiku_game | W5 | pending |
| 12.7.4 (secure chat and filtering; network only, R19) | MUST | - | - | n/a |
| 12.7.5 (links and clicks, as "Web Links off", R45) | MUST (APPROX) | haiku_game | W5 | pending |
| 12.8.2, 12.8.3 (plain text, built-in bitmap font) | MUST | haiku_render | W5 | pending |
| 12.8.4 (title splash lines, own phrases; R61) | MUST (APPROX) | haiku_game | W5 | pending |
| 12.9 subset (FOV, render distance, GUI scale, sensitivity, difficulty, key bindings) | MUST | haiku_game | W5 | pending |
| 12.9.3, 12.9.4, 12.9.5, 12.9.6, 12.9.8 options `Settings` holds beyond the subset (brightness, smooth lighting, clouds, invert mouse, view bobbing, FOV effects, damage tilt, reduced debug info, pause on lost focus, advanced tooltips; R63) | MUST (APPROX) | haiku_game, haiku_render | W5 | pending |
| 12.10.1, 12.10.2 (default bindings whose feature exists; F3 with B, C as in R44, D, G, H, N, P, Q; R65) | MUST | haiku_game | W5 | pending |
| 12.10.3 (tutorial hints; their toasts, 12.5.10, are DEFER; R61) | MUST | - | - | n/a |
| 12.11.1 (F3 debug overlay; R61) | MUST | haiku_game | W5 | pending |
| 12.12 (field of view, camera) | MUST | haiku_render | W5 | pending |
| 12.4.2 (creative inventory; R561) | SHOULD | haiku_items, haiku_game | W7 | pending |
| 12.5.12 and 12.11.3 (spectator menu, mode switcher, F4) | SHOULD | haiku_items, haiku_game | W5 | pending |
| 12.11.2 (Debug Options screen, F3+F6; R61) | SHOULD | haiku_game | W5 | pending |
| 12.5.7 (action text, titles); 12.5.11 (player list); 12.8.1 (formatting codes); 12.12 (smoothing) | SHOULD | haiku_render, haiku_game, haiku_craft | W6 | pending |
| 12.2.1; 12.2.5; 12.3.3 to 12.3.9; 12.4.1; 12.4.3; 12.5.4 (locator, jump bar); 12.5.6; 12.5.10; 12.5.13 (vignette, portal swirl, pumpkin, spyglass, autosave indicator, demo; R62); 12.6; 12.8.4 (credits, end poem; R61); 12.9.1; 12.9.2; 12.9.3 to 12.9.6 and 12.9.8 (every other option; R63); 12.9.7; 12.10.2 (F3 with A, I, L, S, T, V, X, 1 to 4, Esc; R65); 12.13; 12.14 | DEFER | - | - | deferred |

## Section 13: rendering and audio

| Spec sections | Scope label | Owning crate | Wave | Status |
|---|---|---|---|---|
| 13.1.1 to 13.1.7 (distances, chunks, light, AO, sky, clouds, fog, ordering, tints) | MUST | haiku_render | W5 | pending |
| 13.2.1 to 13.2.5 (cube and cross models; generated item icons; one block atlas and one item atlas; display positions for hand, ground, GUI) | MUST | haiku_render | W5 | pending |
| 13.4.1 to 13.4.3, 13.4.5, 13.4.6 (primitive entity models, damage flash, built-in bitmap font) | MUST | haiku_render | W5 | pending |
| 13.6.1 (sky, fog, lighting code paths) | MUST | haiku_render | W5 | pending |
| 13.2 (slab, stair models); 13.3; 13.4.4; 13.5 (break, smoke, flame); 13.6.2 (underwater tint) | SHOULD | haiku_world, haiku_render, haiku_craft | W6 | pending |
| 13.5 (other particles); 13.6.2 (other post-processing); 13.7 (all audio except the sounds of R378 to R380: volumes, attenuation, captions, music, loops, device picker, other sound events) | DEFER | - | - | deferred |

## Section 14: glossary and front matter

| Spec sections | Scope label | Owning crate | Wave | Status |
|---|---|---|---|---|
| 14, front matter (lines 1 to 48, 6369 to 6390) | Reference only | - | - | n/a |
