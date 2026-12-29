# haiku_items

Status: done (wave W2). Contract: `docs/architecture.md` section 3.5.

## Purpose

Item stacks and their durability, the 41-slot player inventory and the
slot of the Super Ender Pearl beside it (R694), containers, block
entities (chest and furnace contents), the open container screens with
their slot click rules, crafting grid matching, furnace-style
processing, and the armor helpers. Depends on haiku_core and
haiku_content only; no world dependency.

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
| 7.2.3 | MUST | Suspicious Stew takes the effect of its flower, by the 17 flowers of the suspicious stew document, section 5 (`stew_effect_of`, R596); the stews of the farmer and of chests take theirs from `StewDraw` (6.5) | haiku_content |
| 10.2.3 step A | MUST | `ArmorStats::reduce`, `ArmorStats::wear` (max(1, floor(a / 4))) | haiku_player |
| 11.9 | MUST | `decode_slot` removes stacks of unknown items and records the name in `DecodeContext::unknown_items` (R13) | haiku_save |
| 12.4 | MUST | `Menu`: slot order, slot rules, every gesture of [L5516] | haiku_game |
| 4.4.12 | MUST | shulker box contents ride on the dropped item (L1712, L1741, R247; `drops_with_contents`), and a placed box restores them (APPROX, R247); chest and furnace contents still spill (`Container::take_all` and `BlockEntities::remove`, [L1743], inferred) | haiku_content (data); haiku_game routes the spill and the explosion; haiku_player places the box |

## APPROX deviations and own rules

The spec is silent on these details; each rule is ours.

- Inventory insertion (pickup, returns): merge first into matching
  stacks with room (the selected slot, then the off-hand, then slots
  0 to 35), then fill the first empty slot of 0 to 35, hotbar first.
  Armor slots never fill this way. The Super Ender Pearl goes into its own
  slot when nothing else is free, so it never comes back (R693).
- On each way into the End `ready_super_pearl` lays the Super Ender Pearl
  into the hotbar when it is in none of his hands (R725).
- The Super Ender Pearl (the owner, 28 December 2026; R693, R694) does not
  leave its player. `Menu::accepts` lets it into his slots only, the drop
  key and the click outside leave it, the catalogue does not replace it on
  the cursor, `PlayerInventory::take_drops` leaves it at a death, and
  `ItemStack::is_super_pearl` tells it from everything else.
  `PlayerInventory::receive_super_pearl` is the gift of the End. Its slot,
  `PlayerInventory::PEARL` (41), takes nothing else and is one of the
  inventory menu alone. The codec of the inventory does not write it: it
  stands in the tail of the player's record (crates/player).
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
  The drop key on the output crafts once and throws out the whole result.
  A remainder goes back into its cell when the cell empties, else
  into the inventory, else into `ClickResult::dropped`.
- Shift-click destinations (each list is tried in order; a list
  that takes nothing passes to the next):

  | Menu | From | To |
  |---|---|---|
  | Inventory | main slot | its armor slot when empty (armor only), the off-hand when empty (a shield only, R650), its own slot (the Super Ender Pearl only, R694), then the hotbar |
  | Inventory | hotbar slot | its armor slot when empty (armor only), the off-hand when empty (a shield only, R650), its own slot (the Super Ender Pearl only, R694), then main |
  | Inventory | grid, armor, off-hand | main then hotbar |
  | Inventory | the slot of the Super Ender Pearl | hotbar then main (R694) |
  | Crafting | player slot | the grid, then hotbar (from main) or main (from hotbar) |
  | Crafting | grid | main then hotbar |
  | Furnace | player slot | input when it has a recipe of the station's kind, else fuel when it burns, else hotbar or main |
  | Furnace | input, fuel | main then hotbar |
  | Furnace | output | hotbar from the right, then main from the bottom right |
  | Chest | player slot | the chest slots in order |
  | Chest | chest slot | hotbar from the right, then main from the bottom right |
  | any | crafting output | as the furnace output, repeating crafts |
  | Wing Loom | player slot | the fruit slot when it is Chorus Fruit, else hotbar or main (R601) |
  | Wing Loom | fruit | main then hotbar |
  | Wing Loom | wings | as the furnace output |

  Each list merges into matching stacks first, then fills empty
  slots.
- Double-click gathers onto the cursor only when the clicked slot is
  empty: partial stacks first, then full ones, in screen order,
  never from an output slot.
- Drags: at most one slot per cursor item; the left drag gives each
  slot floor(count / slots), the right drag one each; the rest stays
  on the cursor.
- The drop key over a slot acts only with an empty cursor.
- What the player throws out on purpose, with the drop key or a click
  outside the window, is `ClickResult::thrown`; what found no room is
  `ClickResult::dropped` (R579).
- Armor wear rounds the quarter down ([L4672] calls the conversion
  inferred).
- Disk layout (architecture section 7 leaves it to the crate): a
  slot is a tag (0 empty, 1 stack, 2 stack with shulker contents,
  R247; tags 0 and 1 are the old presence flag; 3 stack with
  enchantments, R331), the item name, count `u8`, damage `u16`, and the
  stew field: a form `u8` (0 no effect, 1 one effect, 2 a `u8` count of
  two effects or more), then each effect as a fixed code `u8` and ticks
  `u32`. Forms 0 and 1 are the bytes of the flag that the field was
  before R596, so older slots read as they did.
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
  triples of an effect code `u8` (the stew effect codes 0 to 26), an
  amplifier `u8` and ticks `u32`. Tag 5 (compass) is described with its
  row. Tag 6 stood round the gear of a kit of the stronghold until R666
  took its place with the Curse of Vanishing: it is read, and never
  written. Tag 8 is a dye and a trim (R565, R566),
  written round the record of the plain stack (`stack_look.rs`). Tag 9 is the arms of a banner with layers or of
  a shield (R652), written round it in the same way (`stack_arms.rs`): the
  field's colour, the number of layers (at most 6) and a pattern code and
  a colour code for each, a `u8` each. A banner without a layer and a
  shield without arms are written as before. Decoding rejects a tag
  outside 0 to 9, a count of 0 or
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
  8 pedestal, 9 spawner, 10 wing loom, 11 lectern, 12 banner, 13 a sign
  that glows, 14 one that is dyed or waxed; R307, R308,
  R402, R424, R533, R540, R601, R652, R668, R686) and its record. A banner is its arms,
  as under slot tag 9, and only one with a layer has a record at all. A
  wing loom is its fruit slot,
  its wings slot and the ticks of work left (`u32`, at most 400, and 0
  while wings lie in their slot). A lectern is its book (`u8`: 0 none,
  else the number of the `BookId` plus 1) and whether it is fixed
  (`bool`). A spawner is the creature's save slot (`u8`), the wake range
  (`u8`, at least 1) and the delay (`u16`, at most 800). The three R307 tags hold a chest's
  container layout. A brewing stand is three bottle slots, the
  ingredient, the fuel, `fuel_uses` as a `u8`, the running brew's
  reagent (a slot, or none), and `brew_left` as a `u32`; it is refused
  when its brew time is above 400 or disagrees with its reagent. A sign
  is its four front lines, then its four back lines, each a string of
  at most 60 bytes; a line wider than 90 units is refused (R424). One that
  glows has tag 13 and one `u8` more at its end, 1 for the front plus 2 for
  the back (R668); one that does not is written as before. One that is dyed
  or waxed has tag 14 and four `u8` more: the sides that glow, the dyes of
  the front and the back by their places in `DyeColor::ALL`, and 1 for the
  wax (R686).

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
  decode_slot, shimmers (R590)).
- Breaks: `drops_with_contents` (the drops of a broken block with its
  block entity's contents; R247).
- Inventories: `PlayerInventory` (HOTBAR 0..9, MAIN 9..36, ARMOR
  36..40 head to feet, OFFHAND 40, PEARL 41; slot, slot_mut, hand,
  hand_mut, equipment, insert, receive_super_pearl, count, find, remove,
  take_all, take_drops; `ContentCodec`),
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
- The loom and the books of an End ship (R601): `WingLoom` (tick,
  progress_ticks), `LoomStep`, `Menu::wing_loom(pos)`; `BookId`, `Lectern`
  (loose_book, lay, give), and `BookText` (parse, title, pages), which
  refuses a text that does not fit its book. `BookId::TheAether` is the book
  of the dream (R616), which stays on its lectern.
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
