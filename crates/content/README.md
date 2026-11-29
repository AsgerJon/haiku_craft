# haiku_content

The static catalogs of wave W1: 604 blocks, 180 non-block items (763
items with the block items), 551 crafting, 70 cooking, and 204
stonecutting recipes, 13 fuel rows, 59 tool conversions, 8 mobs, 14
biomes, 23 damage types, 7 status effects, 27 block tags, 12 item tags.
Tests: 117 unit tests and 75 spec checks (`cargo test -p haiku_content`).
Contract:
`docs/architecture.md` section 3.2 (decisions R75 to R81).

## Implemented spec sections

All MUST, owned by this crate alone (`docs/coverage.md`):

- 2.6.1, 2.6.2: biome data for the 52 surface biomes: the 14 selected
  (R7) and 38 Stage A variants.
- 4.1.2, 4.1.3, 4.1.5, 4.1.6: harvest tiers, drops, flammability,
  light.
- 4.2: the state property system; 4.3: shapes and collision.
- 4.4.1 to 4.4.12, 4.4.13 (crafting table, furnace family, stonecutter),
  4.4.14
  (bookshelf, ladder, cobweb, TNT), 4.4.16 (bedrock): block catalog.
- 4.6.1 to 4.6.3: block and item tags, as data.
- 6.1.3, 6.1.5 to 6.1.9, 6.2.1 to 6.2.4, 6.3.1 to 6.3.4, 6.3.8, 6.8.3,
  6.11: items, tool materials and mining speed, weapons, food.
- 7.1, 7.2.2, 7.2.3, 7.3, 7.4.2, 7.4.3: recipes, stonecutting, fuels,
  smelting.
- 10.1.1 to 10.1.3: damage types of the v1 sources (R37).

The data parts of the shared rows (6.5.1 to 6.5.4 armor, 8.2.10 spawn
eggs) are built here too; those rows are done when their other owners
pass their gates.

## Errors (C6)

`BlockRegistry::parse_state` and `PropertyKey::parse_value` return
`Result` with the named errors `StateParseError` and
`PropertyValueError`; an integer parse failure is kept as the error's
source. `BlockRegistry::by_name` and `ItemRegistry::by_name` take
name text from outside the code, so they return `Result` with the
named errors `UnknownBlockName` and `UnknownItemName`, each carrying
the rejected text (R81). `BlockRegistry::value` and
`BlockDef::property_index` keep `Option`: they answer whether a block
has a key, so `None` is an answer, not invalid input (R81).

`Content::build()` turns the tables under `src/catalog/` into the
registries. It panics on any bad row or missing row; the tests in
`content.rs` check that every closed-enumeration member and every tag
has exactly one row and that the build succeeds.

`tests/spec_checks.rs` checks the catalog against the spec values
through the public API. A spec row outside v1 is checked as absent,
citing the decision that leaves it out (R75, R76, R79).

## Where the data lives

One file per family, one `pub(crate) const` table per file:

| Folder | Files (spec) |
|---|---|
| `catalog/blocks/` | `technical_and_fluids` (4.4.16, 5.2, 5.5), `stone_and_rock` (4.4.1, the exemplar), `stairs_slabs_walls` (4.4.2), `soil_sand_snow_ice` (4.4.3), `ores_and_minerals` (4.4.4), `wood_families` (4.4.5), `leaves_and_saplings` (4.4.6), `plants_and_crops` (4.4.7), `glass` (4.4.8), `dyed_blocks` (4.4.9), `metal_and_copper` (4.4.10), `lighting` (4.4.11), `containers_and_stations` (4.4.12, 4.4.13), `decorative_and_misc` (4.4.14), `tool_conversions` (6.2.5) |
| `catalog/items/` | `tools`, `armor`, `shield_and_bow`, `food`, `materials`, `utility`, `tool_materials`, `armor_materials` |
| `catalog/recipes/` | `tool_and_armor_recipes`, `building_recipes`, `smelting`, `blasting_and_smoking`, `stonecutting_recipes` (7.3), `fuels` |
| `catalog/mobs/`, `combat/`, `biomes/`, `tags/` | `roster`; `damage_types`, `status_effects`; `overworld_biomes`; `block_tags`, `item_tags` |

The header of each file gives its spec lines, the kinds it covers, and
its expected row count. `BlockKind::all()` and
`ItemKind::all_without_blocks()` list every kind that needs a row.
Never add or rename a variant. If a MUST system needs a kind that is
missing, stop and report it, because that is a contract change (R80
records the last additions, R81 the last removal).

## Row format

Each row is one struct literal that sets its fields by name and starts
from a template, followed by a comma. A comment line above the row
cites the spec:

```rust
  // [L1578] Deepslate 3 / 6 with an axis; drops Cobbled Deepslate.
  BlockRow {
    kind: BlockKind::Rock(RockKind::Deepslate),
    name: "deepslate",
    display_name: "Deepslate",
    hardness: 3.0,
    resistance: 6.0,
    model: BlockModel::Column,
    properties: PropertySpec::AXIS,
    loot: BlockLoot::Item {
      item: ItemKind::Block(BlockKind::Rock(RockKind::CobbledDeepslate)),
      min: 1,
      max: 1,
    },
    ..PICKAXE
  },
```

- Templates: `BlockRow::SOLID` (an opaque cube that drops itself),
  `BlockRow::PLANT` (cross, no collision, washable), and
  `ItemRow::BASE`. A family file may define one private template for
  its shared rule, with a doc that cites the rule line (`PICKAXE` in
  `stone_and_rock.rs` cites [L1572]).
- Every row must set `kind`, `name`, `display_name`, and, for blocks,
  `hardness` and `resistance`. The templates leave these empty or NaN,
  so a missing one panics. Other fields appear only when they differ
  from the template.
- Property schemas are the `PropertySpec::*` constants (`SLAB`,
  `STAIRS`, `WALL`, `CONNECTED`, `LEAVES`, `AGE_7`, and so on).
- Defs that are their own rows: `MobDef`, `BiomeDef`, `DamageTypeDef`,
  `StatusEffectDef`, `ToolMaterialDef`, `ArmorMaterialDef`. Other
  rows: `BlockRow`, `ItemRow`, `RecipeRow`, `CookingRow`, `FuelRow`,
  `ToolConversionRow`, `BlockTagRow`, `ItemTagRow`.

## Naming

- `name` is the display name in snake_case. Lowercase it, turn spaces
  into `_`, and drop apostrophes: "Jack o'Lantern" becomes
  `jack_o_lantern`. A block item uses its block's name, and every name
  is unique among blocks and among items.
- `display_name` is the spec's English name, as the spec writes it.
- Numbers: write floats with a decimal point (`6.0`), chances as
  fractions (10 percent is `0.1`), and times in ticks.

## Citing the spec

Put one comment above each row: `// [L1576] Cobblestone 2 / 6.` Cite
a range as `[L1599-L1601]` and several lines as `[L1583][L1735]`. Cite
only the spec file, never the digests. A value the spec does not give
is APPROX: give it a comment that says so and add it to the list
below.

## Checks that panic

`BlockRegistry::build`, `ItemRegistry::build`, and `Content::build`
reject the following:

- a kind outside the `all` lists, or a kind with two rows;
- a repeated name, or one that is not snake_case;
- a derived flag in `flags` (only `StateFlags::ROW_FLAGS` may be set);
- a property schema with a repeated key, a bad range, or a missing
  model key (`BlockModel::required_keys`), or more than 65,536 states
  in all;
- a loot rule that does not fit its block (for example `Slab` without
  `SlabType`, or a block that drops itself but has no item);
- an item with durability that stacks above 1;
- food or tool values that do not match the item kind;
- a derived tag (`BlockTag::is_derived`) listed in a tag table;
- a fuel item named by two rows;
- a recipe pattern that is not trimmed, or a pattern letter with no
  key.

A row whose model is not `Fluid` may set `fluid: Some(FluidKind::Water)`:
the block always holds a water source and has no `Waterlogged` key
(Seagrass, Tall Seagrass, Kelp, Kelp Plant, R80). `BlockLoot::Amount`
drops one of the block's item per unit of an integer key (Wildflowers,
Leaf Litter).

Every row helper (`BlockRow::PLANT`, `ItemRow::BASE`, `RecipeRow`,
`IngredientRow`) is now used by a table, so none carries
`#[expect(dead_code)]` any more.

## APPROX (our own values)

- Opacity: 15 for opaque cubes; leaves, water, and ice use small
  values of our own ([L406]). Slabs and stairs that are not full, and
  snow below 8 layers, have opacity 0.
- Shapes: the plant outline is 12 high, the torch 10 high, and the
  wall torch runs from 3 to 13 high. Fence and wall collision is 24
  high, as for fence gates. An in-wall gate is lowered by 3 pixels.
  "Left" on stairs is the facing turned counter-clockwise. The partner
  of a Left chest lies clockwise of its facing.
- Default property values where the spec states none (leaf distance
  7, wall post shown, facing north).
- Stem seed drops: 3 rolls at (age + 1) / 15 each ([L1692] gives no
  numbers).
- Stonecutter (L1747): resistance 3.5 (only the hardness is stated); a
  full cube with no facing (the spec gives neither a model nor a facing;
  L6054 says only that its saw shows in a tinted face, a rendering
  matter); no tint kind yet.
- Stonecutter recipes (L2876 to L2888): see `catalog/recipes/
  stonecutting_recipes.rs`, which lists the skipped pairs and the
  reading of two lines. The Copper Block and Cut Copper lines apply to
  each unwaxed stage, stage to stage.
- Rarity and status effect colours (R21). Mob sizes (R11).
- Where the spec gives a hardness only, resistance equals it (Clay,
  Soul Sand, Powder Snow, Hay Bale, Ladder, Glass Pane, the furnace
  family). Plants have resistance 0. Water and Lava have hardness 100;
  Air, Fire, Torch, Wall Torch, and TNT are 0 / 0. "Bedrock" is our
  name for the unbreakable bottom-layer block.
- Opacity 0 for blocks that are not opaque cubes: Chest, Ladder,
  Cobweb, Torch, Wall Torch, Lantern, Iron Bars, fences, fence gates,
  carpets, and beds. Cobweb has no collision; Iron Bars, Ladder,
  Cobweb, torches, and Lantern use the cutout layer. Carpets keep only
  `WASHABLE`, Iron Bars no flags; wooden stairs, slabs, fences, and
  gates keep the `SOLID` flags. Every wood row can be lit by lava.
- Drops: Powder Snow nothing; Wall Torch the Torch item; Tall Grass
  and Large Fern 12.5 percent seeds without shears; Dead Bush 1 stick;
  ripe Wheat 1 Wheat and 0 to 3 seeds; ripe Beetroots 1 Beetroot and 1
  seed (R78).
- Spruce and Birch leaf tints are constants of our own (0x5E8A6B,
  0x9ABD5A).
- Names the spec never writes in English: some tool names (Wooden
  Pickaxe and the like), and the stage-prefixed copper names
  ("Exposed Block of Copper").
- Items: Carrot, Potato, and Beetroot Seeds place their crops; Golden
  Apple, Enchanted Golden Apple, and Pufferfish effects apply always.
- Recipes: a yield of 1 where the spec gives none; the Smoker cross
  layout; the Melon, Packed Ice, and Blue Ice storage inputs. Potato
  smelts and smokes to Baked Potato with 0.35 experience.
- Mobs: armour 0 where the spec table is blank; Sheep drop 1 wool and
  Chickens 1 meat; death messages are ours.
- R80 rows: chains and the lightning rod are 4-pixel rods (L1557 gives
  chains 3 by 3, which needs half pixels); the Lily Pad is 1 high (1.5
  in L1561); vine panels are 1 pixel; Cocoa pod sizes; Wildflowers and
  Leaf Litter use the 1-pixel carpet outline without collision; the
  Lightning Rod takes a six-way facing (default up), with no powered
  state; Copper Grate is see-through (opacity 0, no flags). Hardness 0
  for Vine, Lily Pad, Seagrass, Kelp, Cocoa, and the new bushes and
  grasses (L1683). Drops: Bush, dry grass, Seagrass, and Vine only
  with shears; Tall Seagrass gives 2 Seagrass; Firefly Bush and Cactus
  Flower drop themselves; Sweet Berry Bush and Cocoa drop one berry or
  bean before ripe; the Mushroom Stem drops nothing. Names: Kelp Plant,
  the huge mushroom blocks, Soul and Copper Wall Torch, and the
  stage-prefixed copper names. Recipes: a yield of 1 for Lightning Rod,
  chains, lanterns, Netherite Ingot, Golden Dandelion, mossy blocks,
  and the new dyes; Copper Grate is a diamond of 4 copper blocks (Cut
  Copper takes the square); Chiseled Deepslate is made from Cobbled
  Deepslate slabs. Bush uses the grass tint and Vine the foliage tint.
- Biomes: sky, fog, water, and water fog colours (R21) except the
  Swamp water and foliage; humidity 0.0 for Desert and Savanna, 0.5
  for Frozen River, Ocean, and Frozen Ocean; flower weights Poppy 2 to
  Dandelion 1 (Plains, Forest, Birch Forest, Beach) and Blue Orchid 1
  (Swamp).

- Wool and concrete slabs and stairs (L1702, L1704): concrete slabs and
  stairs have resistance 1.8, since L1704 gives one value. Wool stairs
  have no fuel value, and concrete slabs and stairs are not fuel
  (L2921 to L2923 name only wool blocks and wool slabs). Wool slabs and
  stairs keep the wool flags (LEAVES flammability, lit by lava). Concrete
  slabs and stairs have no smelting or crafting recipe; the stonecutter
  (L2887, stage 1 of 7.3) is their only source, one row per colour.
  Dye recolouring of wool slabs and stairs (L2835) has no row yet.

## DEFER here

Doors, trapdoors, buttons, and pressure plates (SHOULD, R76).
Bamboo, Crimson, and Warped woods, the Azalea family, Rooted Dirt,
Bone Block, the Nether, End, and infested rock, and the other 4.4
rows outside scope (R75, R76). R79 names the rest the spec checks
found: Smooth Quartz, the Basalt and Prismarine families, Crying
Obsidian, Pointed Dripstone, shelves, and the fuel items with no v1
member. The wool and concrete slabs and stairs (L1702, L1704) are now
v1 rows, added against the R79 and R80 deferrals; `architecture.md`
has not yet recorded that decision. R80 lists the scope-gap deferrals by spec line:
the lush-cave plants (Moss, Cave Vines, Spore Blossom, Dripleaf,
Hanging Roots), plants only biomes outside R7 place (Red Shrub, Pink
Petals, Eyeblossoms, Pale Moss, Sea Pickle), blocks of mobs outside
the roster (Torchflower and Pitcher crops, Wither Rose, eggs,
Frogspawn, Froglights), Nether and End materials (Glowstone, End
Rod, Fire Charge), Tinted Glass, Sea Lantern, Conduit, Beacon, Bell,
Candles, Cake, Glow Lichen, and the Wither damage type. Silk touch and fortune are DEFER too, so every drop uses
the fortune 0 value. R81 removes Soul Fire (L2012), which R80 had
added: the scope's 5.5 MUST is ordinary fire, and only Nether
generation (DEFER) places it.

## R81 change

- `by_name` on both registries returns `Result` with
  `UnknownBlockName` or `UnknownItemName` (own files,
  `blocks/unknown_block_name.rs` and `items/unknown_item_name.rs`);
  `parse_state` maps the block error to `StateParseError::UnknownBlock`.
- `BlockKind::SoulFire`, its row in `technical_and_fluids`, and its
  light check are gone; the block count is 539.
- `TagRegistry::blocks` and `TagRegistry::items` use `expect` with a
  reason instead of a bare index.
