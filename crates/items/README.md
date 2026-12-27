# haiku_items

Status: done (wave W2). Contract: `docs/architecture.md` section 3.5.

## Purpose

Item stacks and their durability, the 41-slot player inventory,
containers, block entities (chest and furnace contents), the open
container screens with their slot click rules, crafting grid
matching, furnace-style processing, and the armor helpers. Depends
on haiku_core and haiku_content only; no world dependency.

## Spec sections implemented

Owned rows (`docs/coverage.md`):

| Sections | Label | What is here |
|---|---|---|
| 6.1.1, 6.1.2 | MUST | `ItemStack`: count 1 to max stack, durability `wear`, `stacks_with` |
| 6.5.1 to 6.5.4 | MUST | `EquipmentSlot`, `ArmorStats::of` (pieces count in their slot only), `reduce` (6.5.2), totals and durability tests over the material table (data in haiku_content) |
| 7.2.1 | MUST | `CraftingGrid`: 2 by 2 and 3 by 3, trimmed shaped patterns anywhere, mirroring, exact shapeless multisets, one item per cell per craft |
| 7.4.1, 7.4.4 (blasting, smoking) | MUST | `Furnace::tick`, `cook_total`, `take_xp` |

Supporting rules for rows other crates own (labels from coverage):

| Sections | Label | What is here | Row owner |
|---|---|---|---|
| 6.1.7 | MUST | crafting remainders in `CraftingGrid::consume`; the Lava Bucket's Bucket in the fuel slot | haiku_content |
| 7.2.3 | MUST | Suspicious Stew takes its flower's effect: Allium Fire Resistance 60 ticks, Oxeye Daisy Regeneration 140, Lily of the Valley Poison 220 (R23) | haiku_content |
| 10.2.3 step A | MUST | `ArmorStats::reduce`, `ArmorStats::wear` (max(1, floor(a / 4))) | haiku_player |
| 11.9 | MUST | `decode_slot` removes stacks of unknown items and records the name in `DecodeContext::unknown_items` (R13) | haiku_save |
| 12.4 | MUST | `Menu`: slot order, slot rules, every gesture of [L5516] | haiku_game |
| 4.4.12 | MUST | shulker box contents ride on the dropped item (L1712, L1741, R247; `drops_with_contents`), and a placed box restores them (APPROX, R247); chest and furnace contents still spill (`Container::take_all` and `BlockEntities::remove`, [L1743], inferred) | haiku_content (data); haiku_game routes the spill and the explosion; haiku_player places the box |

## APPROX deviations and own rules

The spec is silent on these details; each rule is ours.

- Inventory insertion (pickup, returns): merge first into matching
  stacks with room (the selected slot, then the off-hand, then slots
  0 to 35), then fill the first empty slot of 0 to 35, hotbar first.
  Armor slots never fill this way.
- Furnace experience: the credit is a single `f32` per furnace.
  Taking any output by any gesture releases the whole credit: its
  whole part plus 1 with the fractional part as chance ([L2899],
  inferred there).
- Furnace progress: the spec gives only the unlit decay of 2 per
  tick. A lit furnace with nothing it can cook (no input, no recipe
  of its kind, output full or different) resets progress to 0.
- Fuel at the Blast Furnace and Smoker: the burn time is divided by
  2 with integer division, rounded down. With no cookable input,
  `cook_total` is the base 200 ticks over the speed multiplier.
- Fuel slot: takes items with a burn time only; the Bucket a Lava
  Bucket leaves stays there until the player takes it.
- Crafting output: a click crafts once onto the cursor only when the
  cursor is empty or can hold the whole result. Shift-click repeats
  the same recipe while the whole result fits in the player slots.
  The drop key on the output crafts once and drops the whole result.
  A remainder goes back into its cell when the cell empties, else
  into the inventory, else into `ClickResult::dropped`.
- Shift-click destinations (each list is tried in order; a list
  that takes nothing passes to the next):

  | Menu | From | To |
  |---|---|---|
  | Inventory | main slot | its armor slot when empty (armor only), then the hotbar |
  | Inventory | hotbar slot | its armor slot when empty (armor only), then main |
  | Inventory | grid, armor, off-hand | main then hotbar |
  | Crafting | player slot | the grid, then hotbar (from main) or main (from hotbar) |
  | Crafting | grid | main then hotbar |
  | Furnace | player slot | input when it has a recipe of the station's kind, else fuel when it burns, else hotbar or main |
  | Furnace | input, fuel | main then hotbar |
  | Furnace | output | hotbar from the right, then main from the bottom right |
  | Chest | player slot | the chest slots in order |
  | Chest | chest slot | hotbar from the right, then main from the bottom right |
  | any | crafting output | as the furnace output, repeating crafts |

  Each list merges into matching stacks first, then fills empty
  slots.
- Double-click gathers onto the cursor only when the clicked slot is
  empty: partial stacks first, then full ones, in screen order,
  never from an output slot.
- Drags: at most one slot per cursor item; the left drag gives each
  slot floor(count / slots), the right drag one each; the rest stays
  on the cursor.
- The drop key over a slot acts only with an empty cursor.
- Armor wear rounds the quarter down ([L4672] calls the conversion
  inferred).
- Disk layout (architecture section 7 leaves it to the crate): a
  slot is a tag (0 empty, 1 stack, 2 stack with shulker contents,
  R247; tags 0 and 1 are the old presence flag; 3 stack with
  enchantments, R331), the item name, count `u8`, damage `u16`, and an
  optional stew effect (a fixed per-effect code `u8` plus ticks `u32`).
  Every non-empty slot then carries an optional custom name (a `bool`,
  and a string of 1 to 50 characters when set) and the prior-work value
  (a `u32`, zero for a fresh item; R401), before any contents or
  enchantments. Tag 2 adds the contents: a `u32` count of 27 and 27
  slots, read as no
  contents when all are empty. Tag 3 adds the enchantments (R331): a
  `u8` count of at least 1, then that many pairs of an enchantment code
  `u8` (the 7.7 table order, 0 to 42, fixed by `enchant_code`) and a
  level `u8`. Tag 4 is a potion (R402): the plain layout, then one
  `u8` potion type code (base index times 3 plus tier index, APPROX,
  `PotionType::code`) after any enchantments. A potion item needs tag 4
  and a potion type, and no other item takes one. Tag 7 is a potion with
  custom data (R547): the tag 4 layout, then an optional custom colour (a
  `bool` and three `u8`), a `u8` count of extra effects and that many
  triples of an effect code `u8` (the stew effect codes 0 to 22), an
  amplifier `u8` and ticks `u32`. Tags 5 (compass) and 6 (issued) are
  described with their rows. Tag 8 is a dye and a trim (R565, R566),
  written round the record of the plain stack (`stack_look.rs`), with
  the issued tag outside. Decoding rejects a tag
  outside 0 to 8, a count of 0 or
  above the max stack, damage on an item without durability or at its
  durability, a stew effect on any item but Suspicious Stew, contents
  on an item that is not a shulker box, and an enchanted slot that
  lists no enchantment, an unknown code, a level outside 1 to the
  maximum, an enchantment the item cannot take, or a repeat or a
  conflict. A container is
  a `u32` slot count (at most 54) and its slots; a furnace is a
  station code, three slots, `burn_left`, `burn_total`, `progress`,
  and `xp_credit`; a block entity is a tag (0 chest, 1 furnace, 2
  dispenser, 3 dropper, 4 crafter, 5 hopper, 6 brewing stand, 7 sign,
  8 pedestal, 9 spawner; R307, R308, R402, R424, R533, R540) and its
  record. A spawner is the creature's save slot (`u8`), the wake range
  (`u8`, at least 1) and the delay (`u16`, at most 800). The three R307 tags hold a chest's
  container layout. A brewing stand is three bottle slots, the
  ingredient, the fuel, `fuel_uses` as a `u8`, the running brew's
  reagent (a slot, or none), and `brew_left` as a `u32`; it is refused
  when its brew time is above 400 or disagrees with its reagent. A sign
  is its four front lines, then its four back lines, each a string of
  at most 60 bytes; a line wider than 90 units is refused (R424).

## DEFER and absent items

- Stack components other than damage and the stew effect (6.1.1):
  custom names, enchantments, dye colours, and trims belong to the
  DEFER renaming, enchanting, dyeing (7.2.4), and trim (6.7) rows.
- The Body slot and animal armor (6.5.1, 6.5.6), other worn items
  (6.5.5), enchantment protection and Breach (6.5.2): DEFER.
- Recipe-book categories and groups, the "Require recipe for
  crafting" rule, and the Crafter (7.2.1); special and transmuting
  recipes, including grid repair (7.2.4); campfire cooking (7.4.4):
  DEFER.
- Screens of 12.4 other than inventory, crafting table, furnace
  family, and chest; locked and named containers: DEFER.
- The recipe book (12.4.3, 7.10): the unlock state and the listing
  are built (R404, `recipe_book_state.rs`). Its widget, the category
  tabs, and the unlock toast (12.5.10) are DEFER.
- SHOULD members of section 3.12 are not added yet: the anvil
  (`MenuKind::Anvil`, `Menu::anvil`, `SlotRef::AnvilLeft`,
  `AnvilRight`, `AnvilResult`; 7.7) and the creative inventory
  (`MenuKind::Creative`, `ClickAction::CreativeTake`; 12.4.2). Both
  rows are W5 and land with haiku_player and haiku_game.

## Public API outline

All items are re-exported from the crate root; no item beyond
section 3.5 is public.

- Stacks: `ItemStack` (new, of, def, max_stack, is_shulker_box,
  stacks_with, split, with_contents, take_contents, with_enchants
  (R331), wear, encode_slot,
  decode_slot).
- Breaks: `drops_with_contents` (the drops of a broken block with its
  block entity's contents; R247).
- Inventories: `PlayerInventory` (HOTBAR 0..9, MAIN 9..36, ARMOR
  36..40 head to feet, OFFHAND 40; slot, slot_mut, hand, hand_mut,
  equipment, insert, count, find, remove, take_all; `ContentCodec`),
  `Container` (new, from_slots, into_slots, len, is_empty, slot,
  slot_mut, take_all),
  `EquipmentSlot::for_piece`, `Hand`.
- Crafting: `CraftingGrid` (new, cell, cell_mut, find_match, consume,
  take_all), `CraftMatch`.
- Processing: `Furnace` (new, tick, cook_total, take_xp),
  `FurnaceTick`.
- Block entities: `BlockEntity` (`ContentCodec`), `BlockEntities`
  (new, positions, get, get_mut, insert, remove, in_chunk,
  take_chunk; ordered by chunk, then block).
- Menus: `Menu` (inventory, crafting_table, furnace, chest, slots,
  stack, click, close), `MenuKind`, `SlotRef`, `ClickAction`,
  `ClickResult`.
- Enchanting table (Spec 7.9, R333): `Menu::enchanting(shelves,
  seed)` with `EnchantState` (the item slot, the Lapis slot, and the
  three offers from R332). `ClickAction::Enchant { offer }` buys an
  offer: it spends the Lapis and enchants the item. The levels are
  paid by the game (`buy_enchant`, crates/game/src/container_input.rs).
  The enchantment seed moves on each purchase; it lives on the session.
- Anvil (Spec 7.7, R401): `Menu::anvil(pos)` with left and right inputs,
  a result, and a name box (`Menu::set_anvil_name`). `plan_anvil`
  (`anvil_plan.rs`) gives the cost and the result: repair with the
  material, combine, enchantment merge, rename, prior work, and the 40
  limit. A take (`ClickResult::levels`, paid by the game) consumes the
  inputs; `anvil_wear` asks the game to wear the anvil.
- Smithing Table (Spec 7.5, R401): `Menu::smithing_table(pos)` with a
  template, base, and addition; `SmithState::result` gives the netherite
  upgrade only. Trims are not built.
- Armor: `ArmorStats` (of, reduce, wear).

Fail-fast rules: a stack of 0 or above its max stack, a split that
empties either part, wear on an item without durability, a grid
that no longer holds the match being consumed, a menu slot the menu
does not show, a hotbar key above 8, and a menu target without its
block entity all panic with a message documented under `# Panics`.
Decoding returns `CodecError`.

## Derive classes (architecture 3.0)

- `Clone, Copy, Debug, PartialEq, Eq, Hash`: `ItemStack`,
  `CraftMatch`, `FurnaceTick`, `EquipmentSlot`, `Hand`, `MenuKind`,
  `SlotRef`.
- `Clone, Copy, Debug, PartialEq`: `ArmorStats` (floats).
- `Clone, Debug, PartialEq`: `PlayerInventory`, `Container`,
  `CraftingGrid`, `Furnace`, `BlockEntity`, `BlockEntities`, `Menu`,
  `ClickAction`, `ClickResult`.

## Tests

147 unit tests (`cargo test -p haiku_items`), in the Tests banner of
each file; the click rules are tested in `menu_click.rs`, the
function-only file that holds them (R34). Spec rules are named after
their section, for example `spec_7_4_2_coal_burns_1600_ticks_and_cooks_8_items`
and `spec_6_5_2_effective_armor_floor_is_20_percent`. Every codec has
a round-trip test.

`tests/spec_checks.rs` holds 8 spec checks through the public API.
Spec rows outside v1 are checked as absent by name with the decision
that leaves them out, and the whole-game recipe counts of [L2806] as
upper bounds (R82).
