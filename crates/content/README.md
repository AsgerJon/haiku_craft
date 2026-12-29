# haiku_content

The static catalogs, counted as the tests pin them after R695: 1194
block rows, 298 items that are no blocks, 284 stonecutting recipes, 26
fuel rows, 22 mobs (the last are the Iron Golem, the Zombie Villager and
the Witch of R576 and the Mooshroom of R596), 28 status effects, 39
block tags and 12 item tags; crafting recipes, five of them for dyes
(R565) and 17 for the arms of banners and shields (R652, `BannerArms`,
`ArmsRecipe`), cooking recipes, tool conversions, biomes and damage types are
not recounted here. The trades of the villagers (R573) are in `catalog/trades/`.
What the creatures are heard doing (`MobCue`) and the numbers of their voices
(`VOICE_PLAN`, `catalog/mobs/voices.rs`, for the owner to tune) are here too
(R608).
Tests: `cargo test -p haiku_content`.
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
- 10.1.1 to 10.1.3: damage types of the v1 sources (R37), and `Rammed` of our
  own for the straight hit of the dragon (R640).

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
| `catalog/blocks/` | `banners` (4.4.5, 6.10.1), `technical_and_fluids` (4.4.16, 5.2, 5.5), `stone_and_rock` (4.4.1, the exemplar), `stairs_slabs_walls` (4.4.2), `soil_sand_snow_ice` (4.4.3), `ores_and_minerals` (4.4.4), `wood_families` (4.4.5), `leaves_and_saplings` (4.4.6), `plants_and_crops` (4.4.7), `glass` (4.4.8), `dyed_blocks` (4.4.9), `metal_and_copper` (4.4.10), `lighting` (4.4.11), `containers_and_stations` (4.4.12, 4.4.13), `decorative_and_misc` (4.4.14), `tool_conversions` (6.2.5) |
| `catalog/items/` | `tools`, `armor`, `shield_and_bow`, `food`, `materials`, `utility`, `tool_materials`, `armor_materials`, `super_pearl` (the owner's, R693) |
| `catalog/recipes/` | `tool_and_armor_recipes`, `building_recipes`, `smelting`, `blasting_and_smoking`, `stonecutting_recipes` (7.3), `fuels` |
| `catalog/mobs/`, `combat/`, `biomes/`, `tags/` | `roster`; `damage_types`, `status_effects`; `overworld_biomes`; `block_tags`, `item_tags` |
| `catalog/enchantments.rs` | the 43 enchantments (7.7, 10.8; R330) |
| `enchantments/` | `effect_values` (10.6.1, 10.7, 10.8.3, 10.8.4; the values the game applies, R335) |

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
  `StatusEffectDef`, `ToolMaterialDef`, `ArmorMaterialDef`,
  `EnchantmentDef`. Other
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
- a `fortune` rule that the loot has no use for (R675);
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
Leaf Litter). `BlockLoot::Potted` drops the flower pot and the plant it
holds (Potted kinds, R377; the set of 38 pottable plants is APPROX).
`BlockLoot::ToolOr` gives one thing to the tools it names and another to
every other break (Amethyst Cluster, Decorated Pot, R675).

Silk Touch and Fortune (R675) are two fields beside `loot`, and a row
sets them only where it is an exception:

- `silk`: by default (`SilkRule::ByLoot`) Silk Touch gives the block's own
  item in place of the loot, also where the loot is `Nothing`. A block
  without an item, and a plant with `ShearsOr`, keep their loot.
  `SilkRule::NoDifference` is for a block that must never drop itself, as a
  Spawner or an infested block.
- `fortune`: by default (`FortuneRule::NoDifference`) nothing. `Multiplies`
  is the formula of the ores, `Adds` the bonus count with a limit,
  `Chances` the raised chance of a rare drop, and `Leaves` the table of
  the leaves.

With Silk Touch no block gives experience, whatever its `xp` says.

Every row helper (`BlockRow::PLANT`, `ItemRow::BASE`, `RecipeRow`,
`IngredientRow`) is now used by a table, so none carries
`#[expect(dead_code)]` any more.

## APPROX (our own values)

- Tally Gate (R695, docs/challenge_gates_design.md): one block for the
  gates before the challenge rooms of a stronghold, all of it our own. Its
  states are the side of the arena, the cell in the gate (0 to 11), the
  number of its marks (1 to 5) and `Open`, 480 in all. It has the values of
  Bedrock, no item and no drop, lets light through and gives none. Shut it
  is a pane 8 thick, open it is nothing. It stands in the last table, so
  that no earlier state has another number.
- Opacity: 15 for opaque cubes; leaves, water, and ice use small
  values of our own ([L406]). Slabs and stairs that are not full, and
  snow below 8 layers, have opacity 0.
- Shapes: the plant outline is 12 high, the torch 10 high, and the
  wall torch runs from 3 to 13 high. Fence and wall collision is 24
  high, as for fence gates. An in-wall gate is lowered by 3 pixels. An
  open gate has two leaves on the side it faces, each 8 long and 3 thick
  at its end of the cell, and no collision (R625).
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
- Composter (L1741, R231): resistance 0.6 (only the hardness is stated);
  its four walls are 2 thick and as tall as the block, around an open
  interior with no floor box (the spec gives no shape); the block below
  forms the floor. It drops itself (the spec gives no drop). Its recipe
  is shapeless, takes any wooden slab in each of 7 slots, and yields 1
  (L2833 gives neither shape nor yield). Its level (0 to 8, L1520) is
  the fill, and level 8 shows the ready top. Composting, the bone meal
  output at level 8, and the compost surface are not built.
- Bee Nest (L1741, R232) and Beehive (L1741, R232): resistance equal to
  the hardness (0.3 and 0.6; only the hardness is stated); axe; a full
  opaque cube, facing north by default (the spec gives no facing or
  opacity); a drop of itself (the spec gives none). Their honey level
  0 to 5 (L1520) is the state. The honey front shows at level 5
  (APPROX). The Beehive's recipe is shapeless, 6 planks and 3
  honeycombs, and yields 1 (L2853 gives neither shape nor yield). Bees,
  honey extraction, and the honey drop are not built.
- Suspicious Sand and Suspicious Gravel (L1609, R241): resistance 0.25
  (only the hardness is stated); no item (the spec names none); the
  dusted property (0 to 3, L1520) is a gap, so stage 0 is the look for
  every state (brushing is not built); requires_tool false (no harvest
  rule is given); a Cube with the default light and opacity.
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
  carpets, beds, and Composter. Cobweb has no collision; Iron Bars, Ladder,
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
  Chickens 1 meat; death messages are ours. The Villager (R430) has
  armour 0, our size, and XP 1 to 3, all APPROX; its job sites are in
  `mobs/profession.rs` and `mobs/job.rs`.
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
- Shulker Box (L1712, L1741, R237): 2 / 2 as stated, and a drop of
  itself. The stored items are copied onto the dropped box (L1712), so
  they ride on the item and a placed box restores them (R247, APPROX
  for the placement); chests and furnaces still spill when broken.
  Six facings, default up: the lid opens away from what the box was set
  against (R681). The model is a base over the half behind the facing with
  a lid drawn apart from the mesh (`StateInfo::drawn`), and the box is met
  as a whole cell. Opacity 0 and the Cutout layer (APPROX), so
  the box does not hide the faces it touches while its lid is up. No
  waterlogged key, no flammability, and no tool requirement (APPROX; the
  spec names pickaxe speed only, L2432). Stacks to 1 (L2367). The open
  state defaults to false (APPROX: the spec gives no default open state).
  Dyeing:
  16 shapeless rows, a plain box and a dye, yield 1 (L2862 gives no count,
  APPROX). The spec gives no recipe for the plain box, and no group of
  dyed boxes is in the catalog, so only the plain box is dyed (R237).
  The dyed box keeps the contents of the box it was made from (L2862,
  R247).
- Honey Block and Slime Block (L1610): the spec gives no hardness or
  resistance, so both are 0 / 0. Honey Block collision is 15 high
  (`CollisionRule::Height(15)`, L1560) without the 1 pixel inset of
  its hitbox. Stickiness (L2268) is not in either row.
- Honey Block recipe (L2843): 4 honey bottles give 1 block; the yield
  of 1 is ours (the spec gives none), and there is no reverse recipe.
- Honeycomb Block (L1751): resistance 0.6 (only the hardness is
  stated); no tool is named. Its recipe (4 honeycombs for 1 block,
  yield 1 APPROX) has no reverse, since L2843 names none for it.
- Sponge and Wet Sponge (L1751, hoe by L1780): resistance 0.6 (only
  the hardness is stated). Water absorption (L2310) and drying are
  mechanics that are not implemented. R400 adds the furnace row Wet
  Sponge gives Sponge (L2935, 0.15) and the furnace burn of Dried Kelp
  Block (L2909, 4001 ticks), so both are in the smelting and fuel
  tables.
- Dried Kelp Block (L1751, hoe by L1780): 0.5 / 2.5 as stated. Recipe
  (L2843): 9 dried kelp in a 3x3, and 9 back; both are stated.
- Glowstone (L1725 for light 15): recipe 4 glowstone dust for 1 block,
  yield 1 APPROX (L2843 names no yield), no reverse.
- Glowstone, Sea Lantern, Ochre, Verdant, and Pearlescent Froglight
  (L1725): hardness and resistance 0.3 (no value given), any tool.
  Glowstone breaks into 2 to 4 dust (R674) and a Sea Lantern into 2 to 3
  Prismarine Crystals (R675, a figure of our own); each Froglight drops
  itself (no drop rule given). None has a recipe, since the
  spec names none for them. The pack has no bottom file for the three
  froglights, so their bottoms draw the procedural tile.

- Respawn Anchor (L1459, L2421): the pickaxe is APPROX (only the diamond
  tier is named; L2432 lists no anchor). The immovable flag (L1476,
  L2265) is a gap, as `StateFlags` has no bit for it.
- Flower Pot: light 0 is APPROX (the light list, L1724 to L1736, does not
  name it).
- Copper Bulb (four stages): the lit and powered defaults are false
  (APPROX: the spec gives no default for either).
- Copper Chest (four stages, R242): the SOLID and HAS_BLOCK_ENTITY flags
  are APPROX (the spec states none; it "shares chest behavior", L1718).
- Nether Portal (R249): hardness -1 and resistance 0, no drop or item,
  opacity 0, and the default x axis are APPROX (the spec gives light 11,
  L1729, and the two orientations, L136). Its pane, 6 to 10 across, is
  the portal model of the certified texture data. The `HorizontalAxis`
  key shares the name "axis" with `Axis`.
- Nether biomes (R249): the five rows' temperature 2.0, no rain, and
  their sky and water colours are APPROX; their fog colours follow
  L6035's words with values of our own. Only Soul Sand Valley spawns a
  `MobKind` (Skeleton, L3387).
- Nether Quartz Ore and Nether Quartz (R255): the drop count 1 and the
  light 0 are APPROX (L1636 gives no count; L1725 and L1726 do not name
  the ore). Quartz Block as four Nether Quartz gives 1 and Granite as
  Diorite plus Nether Quartz gives 1 (APPROX: L2841 and L2842 give no
  yield). The Nether Quartz picture is `quartz.png` (R255, APPROX).
- Stronghold blocks (R528, the design specification "a better
  stronghold", sections 4, 6, 8.6, 10, 14.1): 15 block rows in
  `catalog/blocks/stronghold.rs` and the Ender Compass item. The warded
  bricks, their two stairs, the Warded Obsidian, the Warded Grate, the
  Ward, the Provision Chest, and the Warded Lamp (R531: only the `Lit`
  state, off by default, light 15 while lit, the Redstone Lamp's
  pictures) are unbreakable as Bedrock (hardness -1,
  resistance 3,600,000, no drop, no item) and stand apart from the
  `RockKind` families. They are not spawn floors (APPROX). The Ward gives
  light 7 (APPROX). The Brazier is 3.5 / 3.5 with a pickaxe (APPROX), has
  only the `Lit` state (off by default), and gives light 15 while lit.
  The Pedestal and Keystone Pedestal are 0.8 / 0.8 with a pickaxe (APPROX,
  as the Quartz Block), carry the block-entity flag (APPROX: it keeps a
  piston off them), and have APPROX recipes (a quartz slab, a quartz
  block or a Block of Diamond, and a quartz slab in a column). All
  pictures are existing pack files (`BLOCK_FILE_ALIASES`).

## DEFER here

The copper doors and trapdoors, unwaxed and waxed, one per stage, are
built (R420, R423; the waxed forms are shapeless recipes, L2849). Bamboo,
Crimson, and Warped woods, the Azalea family, Rooted Dirt,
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
Candles, Cake, Glow Lichen, and the Wither damage type. Silk Touch and
Fortune were DEFER too until R675. R81 removes Soul Fire (L2012), which
R80 had added: the scope's 5.5 MUST is ordinary fire, and only Nether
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
