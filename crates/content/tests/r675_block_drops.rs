//! The drops of the owner's second playtest report, issue 4 (R674, R675):
//! Silk Touch, Fortune, and the blocks that gave themselves for want of a
//! rule. The figures are those of the report and of Spec 4.1.3 and 4.4.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{
  BlockKind, BlockLoot, BlockStateId, Content, CropKind, DropContext,
  DyeColor, FoodKind, FortuneRule, ItemKind, LeafType, OreKind, PottedPlant,
  PropertyKey, RockKind, SeedKind, SilkRule, SlabType, ToolKind, WoodType,
};
use haiku_core::Rng;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Breaks of one block in the tests that look at every count a roll gives.
const MANY: usize = 600;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// A break with the right tool, without an enchantment.
fn plain() -> DropContext {
  DropContext::mined(true, false)
}

/// A break with the right tool and Silk Touch.
fn silk() -> DropContext {
  DropContext {
    silk_touch: true,
    ..plain()
  }
}

/// A break with the right tool and Fortune `level`.
fn fortune(level: u8) -> DropContext {
  DropContext {
    fortune: level,
    ..plain()
  }
}

/// The drops of `state` as kinds with their counts.
fn drops_of(
  state: BlockStateId,
  how: DropContext,
  rng: &mut Rng,
) -> Vec<(ItemKind, u8)> {
  let c = Content::get();
  c.block_drops(state, how, rng)
    .into_iter()
    .map(|d| (c.items.def(d.item).kind, d.count))
    .collect()
}

/// The drops of one break of `kind` in its default state.
fn one_break(kind: BlockKind, how: DropContext) -> Vec<(ItemKind, u8)> {
  let state = Content::get().blocks.default_state(kind);
  drops_of(state, how, &mut Rng::new(675))
}

/// `kind` with its property `key` set to `value`.
fn with(kind: BlockKind, key: PropertyKey, value: u8) -> BlockStateId {
  let blocks = &Content::get().blocks;
  blocks.with_value(blocks.default_state(kind), key, value)
}

/// Every count of `item` that many breaks of `state` give, 0 for a break
/// without it, sorted and each one once.
fn counts(state: BlockStateId, how: DropContext, item: ItemKind) -> Vec<u8> {
  let mut rng = Rng::new(675);
  let mut all: Vec<u8> = (0..MANY)
    .map(|_| {
      drops_of(state, how, &mut rng)
        .into_iter()
        .filter(|&(kind, _)| kind == item)
        .map(|(_, count)| count)
        .sum::<u8>()
    })
    .collect();
  all.sort_unstable();
  all.dedup();
  all
}

/// The item of the block `kind`.
fn block(kind: BlockKind) -> ItemKind {
  ItemKind::Block(kind)
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[test]
fn r675_silk_touch_lifts_every_block_that_no_row_excepts() {
  let c = Content::get();
  let mut lifted = 0;
  for def in c.blocks.defs() {
    let id = c.blocks.id(def.kind);
    if c.items.block_item(id).is_none() {
      continue;
    }
    let excepted = match def.silk {
      SilkRule::NoDifference => true,
      SilkRule::Itself => false,
      // Shears alone take these; a bed drops from its head half only, and
      // the default state is the foot.
      SilkRule::ByLoot => matches!(
        def.loot,
        BlockLoot::ShearsOr { .. } | BlockLoot::BedHead
      ),
    };
    if excepted {
      continue;
    }
    let got = one_break(def.kind, silk());
    assert_eq!(got.len(), 1, "{}: {got:?}", def.name);
    assert_eq!(got[0].0, block(def.kind), "{}", def.name);
    lifted += 1;
  }
  assert!(lifted > 0, "the sweep found blocks");
}

#[test]
fn r675_the_blocks_of_the_report_and_the_spec_with_and_without_silk_touch() {
  let rock = |k: RockKind| BlockKind::Rock(k);
  let (dirt, dust) = (block(BlockKind::Dirt), ItemKind::GlowstoneDust);
  let netherrack = block(rock(RockKind::Netherrack));
  // (block, what a plain break gives, how many)
  for (kind, item, plenty) in [
    (BlockKind::Bookshelf, ItemKind::Book, vec![3]),
    (BlockKind::Ore(OreKind::Iron), ItemKind::RawIron, vec![1]),
    (BlockKind::Glowstone, dust, vec![2, 3, 4]),
    (
      BlockKind::SeaLantern,
      ItemKind::PrismarineCrystals,
      vec![2, 3],
    ),
    (BlockKind::Clay, ItemKind::ClayBall, vec![4]),
    (BlockKind::SnowBlock, ItemKind::Snowball, vec![4]),
    (BlockKind::Campfire, ItemKind::Charcoal, vec![2]),
    (BlockKind::GrassBlock, dirt, vec![1]),
    (BlockKind::Mycelium, dirt, vec![1]),
    (BlockKind::CrimsonNylium, netherrack, vec![1]),
    (
      rock(RockKind::Stone),
      block(rock(RockKind::Cobblestone)),
      vec![1],
    ),
    (
      rock(RockKind::Deepslate),
      block(rock(RockKind::CobbledDeepslate)),
      vec![1],
    ),
    (
      BlockKind::Melon,
      ItemKind::Food(FoodKind::MelonSlice),
      vec![3, 4, 5, 6, 7],
    ),
  ] {
    let state = Content::get().blocks.default_state(kind);
    assert_eq!(counts(state, plain(), item), plenty, "{kind:?}");
    let whole = counts(state, plain(), block(kind));
    assert_eq!(whole, [0], "{kind:?} never drops itself");
    assert_eq!(one_break(kind, silk()), [(block(kind), 1)], "{kind:?}");
  }
  // These give nothing without Silk Touch.
  for kind in [
    BlockKind::Glass,
    BlockKind::GlassPane,
    BlockKind::TintedGlass,
    BlockKind::StainedGlass(DyeColor::Red),
    BlockKind::Ice,
    BlockKind::PackedIce,
    BlockKind::BlueIce,
    BlockKind::LargeAmethystBud,
    BlockKind::MushroomStem,
    BlockKind::Sculk,
    BlockKind::SculkVein,
    BlockKind::SculkCatalyst,
    BlockKind::SculkShrieker,
    BlockKind::SculkSensor,
    BlockKind::CalibratedSculkSensor,
  ] {
    assert!(one_break(kind, plain()).is_empty(), "{kind:?}");
    assert!(one_break(kind, fortune(3)).is_empty(), "{kind:?}: Fortune");
    assert_eq!(one_break(kind, silk()), [(block(kind), 1)], "{kind:?}");
  }
}

#[test]
fn r675_silk_touch_makes_no_difference_to_these() {
  // Not to be had at all (L1741, L1751, L1579, L1590).
  for kind in [
    BlockKind::Spawner,
    BlockKind::TrialSpawner,
    BlockKind::Vault,
    BlockKind::ReinforcedDeepslate,
    BlockKind::BuddingAmethyst,
  ] {
    assert!(one_break(kind, silk()).is_empty(), "{kind:?}");
  }
  // What stands for another block or has no item of its own.
  let torch = [(block(BlockKind::Torch), 1)];
  assert_eq!(one_break(BlockKind::WallTorch, silk()), torch);
  let dirt = [(block(BlockKind::Dirt), 1)];
  assert_eq!(one_break(BlockKind::Farmland, silk()), dirt);
  let infested = BlockKind::Rock(RockKind::InfestedStone);
  let host = [(block(BlockKind::Rock(RockKind::Stone)), 1)];
  assert_eq!(one_break(infested, silk()), host, "L1577");
  let cake = BlockKind::DyedCandleCake(DyeColor::Blue);
  let candle = [(block(BlockKind::DyedCandle(DyeColor::Blue)), 1)];
  assert_eq!(one_break(cake, silk()), candle, "L1709");
  let potted = BlockKind::Potted(PottedPlant::Sapling(WoodType::Oak));
  assert_eq!(one_break(potted, silk()).len(), 2, "the pot and the plant");
  let young = BlockKind::Crop(CropKind::Wheat);
  let seeds = [(ItemKind::Seeds(SeedKind::Wheat), 1)];
  assert_eq!(one_break(young, silk()), seeds);
  // Plants that only shears take whole (L1687), and the chorus plant.
  for kind in [
    BlockKind::ShortGrass,
    BlockKind::TallGrass,
    BlockKind::DeadBush,
    BlockKind::Vine,
    BlockKind::GlowLichen,
    BlockKind::ChorusPlant,
  ] {
    let state = Content::get().blocks.default_state(kind);
    assert_eq!(counts(state, silk(), block(kind)), [0], "{kind:?}");
  }
  let shears = DropContext::mined(true, true);
  let lichen = one_break(BlockKind::GlowLichen, shears);
  assert_eq!(lichen, [(block(BlockKind::GlowLichen), 1)], "shears");
}

#[test]
fn r675_silk_touch_does_not_replace_the_tool_a_block_needs() {
  let wrong = DropContext {
    tool_correct: false,
    ..silk()
  };
  let c = Content::get();
  let mut rng = Rng::new(675);
  for kind in [
    BlockKind::Rock(RockKind::Stone),
    BlockKind::Ore(OreKind::Diamond),
    BlockKind::SnowBlock,
    BlockKind::Cobweb,
  ] {
    assert!(one_break(kind, wrong).is_empty(), "{kind:?} (L1444)");
    let state = c.blocks.default_state(kind);
    assert_eq!(c.block_xp(state, wrong, &mut rng), 0, "{kind:?}");
  }
  let web = [(block(BlockKind::Cobweb), 1)];
  assert_eq!(one_break(BlockKind::Cobweb, silk()), web, "L1751");
}

#[test]
fn r675_layers_slabs_petals_and_candles_drop_as_many_as_there_are() {
  let mut rng = Rng::new(675);
  let snow = with(BlockKind::SnowLayer, PropertyKey::Layers, 5);
  let balls = [(ItemKind::Snowball, 5)];
  assert_eq!(drops_of(snow, plain(), &mut rng), balls);
  let layers = [(block(BlockKind::SnowLayer), 5)];
  assert_eq!(drops_of(snow, silk(), &mut rng), layers, "L1611");
  let double = SlabType::Double.index();
  let stone = BlockKind::RockSlab(RockKind::Stone);
  let candle = BlockKind::Candle;
  let red = BlockKind::DyedCandle(DyeColor::Red);
  for (kind, key, value, count) in [
    (stone, PropertyKey::SlabType, double, 2),
    (BlockKind::PinkPetals, PropertyKey::FlowerAmount, 3, 3),
    (candle, PropertyKey::Candles, 4, 4),
    (red, PropertyKey::Candles, 2, 2),
  ] {
    let state = with(kind, key, value);
    for how in [plain(), silk(), fortune(3)] {
      let got = drops_of(state, how, &mut rng);
      assert_eq!(got, [(block(kind), count)], "{kind:?}");
    }
  }
}

#[test]
fn r675_experience_is_for_the_right_tool_and_never_with_silk_touch() {
  let c = Content::get();
  let mut rng = Rng::new(675);
  for (kind, least, most) in [
    (BlockKind::Sculk, 1, 1),
    (BlockKind::SculkCatalyst, 5, 5),
    (BlockKind::SculkShrieker, 5, 5),
    (BlockKind::SculkSensor, 5, 5),
    (BlockKind::CalibratedSculkSensor, 5, 5),
    (BlockKind::Ore(OreKind::Diamond), 3, 7),
    (BlockKind::Spawner, 15, 43),
  ] {
    let state = c.blocks.default_state(kind);
    for how in [plain(), fortune(3)] {
      for _ in 0..50 {
        let xp = c.block_xp(state, how, &mut rng);
        assert!((least..=most).contains(&xp), "{kind:?}: {xp}");
      }
    }
    assert_eq!(c.block_xp(state, silk(), &mut rng), 0, "{kind:?} (L4852)");
  }
}

#[test]
fn r674_fortune_raises_glowstone_dust_but_never_above_four() {
  let state = Content::get().blocks.default_state(BlockKind::Glowstone);
  let dust = ItemKind::GlowstoneDust;
  let sum = |how: DropContext| -> u32 {
    let mut rng = Rng::new(674);
    (0..10 * MANY)
      .map(|_| u32::from(drops_of(state, how, &mut rng)[0].1))
      .sum()
  };
  let mut before = sum(plain());
  for level in 1..=3 {
    assert_eq!(counts(state, fortune(level), dust), [2, 3, 4]);
    let more = sum(fortune(level));
    assert!(more > before, "level {level}: {more} after {before}");
    before = more;
  }
}

#[test]
fn r675_fortune_multiplies_ores_and_adds_to_redstone_and_melons() {
  let of = |kind: BlockKind| Content::get().blocks.default_state(kind);
  let coal = of(BlockKind::DeepslateOre(OreKind::Coal));
  assert_eq!(counts(coal, fortune(1), ItemKind::Coal), [1, 2], "L1467");
  assert_eq!(counts(coal, fortune(3), ItemKind::Coal), [1, 2, 3, 4]);
  let lapis = of(BlockKind::Ore(OreKind::Lapis));
  let most = counts(lapis, fortune(3), ItemKind::LapisLazuli);
  assert!(most.iter().all(|n| (4..=36).contains(n)), "{most:?}");
  assert!(most.iter().any(|&n| n > 9), "more than without Fortune");
  let redstone = of(BlockKind::Ore(OreKind::Redstone));
  let dust = counts(redstone, fortune(3), ItemKind::Redstone);
  assert_eq!(dust, [4, 5, 6, 7, 8], "L1630");
  let slice = ItemKind::Food(FoodKind::MelonSlice);
  let slices = counts(of(BlockKind::Melon), fortune(3), slice);
  assert_eq!(slices, [3, 4, 5, 6, 7, 8, 9], "never above a whole melon");
  let debris = of(BlockKind::AncientDebris);
  let whole = counts(debris, fortune(3), block(BlockKind::AncientDebris));
  assert_eq!(whole, [1], "always itself (L1638)");
}

#[test]
fn r675_fortune_raises_the_chance_of_flint_and_of_gold() {
  let rare = FortuneRule::Chances([0.14, 0.25, 1.0]);
  let gilded = BlockKind::Rock(RockKind::GildedBlackstone);
  let blocks = &Content::get().blocks;
  for kind in [BlockKind::Gravel, gilded] {
    assert_eq!(blocks.def(blocks.id(kind)).fortune, rare, "{kind:?}");
  }
  let gravel = blocks.default_state(BlockKind::Gravel);
  assert_eq!(counts(gravel, fortune(3), ItemKind::Flint), [1], "L1609");
  let own = block(BlockKind::Gravel);
  assert_eq!(counts(gravel, silk(), own), [1], "never Flint");
  let stone = blocks.default_state(gilded);
  let nuggets = counts(stone, fortune(3), ItemKind::GoldNugget);
  assert_eq!(nuggets, [2, 3, 4, 5], "L1581");
  assert_eq!(counts(stone, plain(), block(gilded)), [0, 1], "otherwise");
  assert_eq!(counts(stone, silk(), block(gilded)), [1], "always");
}

#[test]
fn r675_fortune_raises_the_chances_of_leaves_by_the_table() {
  let blocks = &Content::get().blocks;
  let of = |leaf: LeafType| {
    blocks.def(blocks.id(BlockKind::Leaves(leaf))).fortune
  };
  let table = |sapling: [f32; 3]| FortuneRule::Leaves {
    sapling,
    stick: [0.0222, 0.025, 0.0333, 0.1],
    apple: [0.0056, 0.00625, 0.0083, 0.025],
  };
  let standard = table([0.0625, 0.0833, 0.1]);
  assert_eq!(of(LeafType::Oak), standard, "L1677");
  assert_eq!(of(LeafType::Azalea), standard, "L1677");
  assert_eq!(of(LeafType::Jungle), table([0.0278, 0.03125, 0.0417]));
  let birch = blocks.default_state(BlockKind::Leaves(LeafType::Birch));
  let apple = ItemKind::Food(FoodKind::Apple);
  assert_eq!(counts(birch, fortune(3), apple), [0], "only the two oaks");
}

#[test]
fn r675_fortune_adds_to_ripe_crops_and_to_the_seeds_of_grass() {
  let ripe = |crop, age| with(BlockKind::Crop(crop), PropertyKey::Age, age);
  let carrot = ItemKind::Food(FoodKind::Carrot);
  let carrots = CropKind::Carrots;
  let grown = counts(ripe(carrots, 7), fortune(3), carrot);
  assert_eq!(grown, [1, 2, 3, 4], "L1689");
  let young = counts(ripe(carrots, 6), fortune(3), carrot);
  assert_eq!(young, [1], "a young one gives back what was planted");
  let seeds = ItemKind::Seeds(SeedKind::Wheat);
  let wheat = ripe(CropKind::Wheat, 7);
  assert_eq!(counts(wheat, plain(), seeds), [0, 1, 2, 3]);
  assert_eq!(counts(wheat, fortune(2), seeds), [0, 1, 2, 3, 4, 5]);
  assert_eq!(counts(wheat, fortune(3), ItemKind::Wheat), [1]);
  let blocks = &Content::get().blocks;
  let grass = blocks.default_state(BlockKind::ShortGrass);
  assert_eq!(counts(grass, plain(), seeds), [0, 1], "L1687");
  assert_eq!(counts(grass, fortune(3), seeds), [0, 1, 2, 3, 4]);
}

#[test]
fn r675_an_amethyst_cluster_gives_more_to_a_pickaxe() {
  let blocks = &Content::get().blocks;
  let cluster = blocks.default_state(BlockKind::AmethystCluster);
  let shard = ItemKind::AmethystShard;
  let pick = DropContext {
    tool: Some(ToolKind::Pickaxe),
    ..plain()
  };
  assert_eq!(counts(cluster, pick, shard), [4], "L1590");
  assert_eq!(counts(cluster, plain(), shard), [2], "L1590");
  let rich = DropContext { fortune: 3, ..pick };
  assert_eq!(counts(cluster, rich, shard), [4, 8, 12, 16]);
}

#[test]
fn r675_a_chorus_flower_drops_itself() {
  let flower = BlockKind::ChorusFlower;
  assert_eq!(one_break(flower, plain()), [(block(flower), 1)], "L1465");
}
