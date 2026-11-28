//! Spec 6.8.3, 6.8.4 (L2642-L2698): expected rows 40.
//!
//! Kinds: `Food(f)` for the 40 `FoodKind`s, each with its `FoodDef` and
//! `use_kind: ItemUse::Eat`; stews stack to 1 (L2367). Carrot and Potato
//! place their crops (`places`).
//!
//! Row format and naming: crates/content/README.md.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::items::item_row::ItemRow;
use crate::{
  BlockKind, CropKind, FoodDef, FoodEffect, FoodKind, ItemKind, ItemUse,
  Rarity, StatusEffect,
};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Food rows of Spec 6.8.3 and 6.8.4, one per food kind.
pub(crate) const FOOD: &[ItemRow] = &[
  // [L2646] Apple 4 / 0.3.
  ItemRow {
    kind: ItemKind::Food(FoodKind::Apple),
    name: "apple",
    display_name: "Apple",
    food: Some(FoodDef {
      nutrition: 4,
      saturation_modifier: 0.3,
      always_edible: false,
      eat_ticks: 32,
      effects: &[],
      clears_poison: false,
      remainder: None,
    }),
    use_kind: ItemUse::Eat,
    ..ItemRow::BASE
  },
  // [L2647] Baked Potato 5 / 0.6.
  ItemRow {
    kind: ItemKind::Food(FoodKind::BakedPotato),
    name: "baked_potato",
    display_name: "Baked Potato",
    food: Some(FoodDef {
      nutrition: 5,
      saturation_modifier: 0.6,
      always_edible: false,
      eat_ticks: 32,
      effects: &[],
      clears_poison: false,
      remainder: None,
    }),
    use_kind: ItemUse::Eat,
    ..ItemRow::BASE
  },
  // [L2648] Beef (raw) 3 / 0.3.
  ItemRow {
    kind: ItemKind::Food(FoodKind::Beef),
    name: "beef",
    display_name: "Beef (raw)",
    food: Some(FoodDef {
      nutrition: 3,
      saturation_modifier: 0.3,
      always_edible: false,
      eat_ticks: 32,
      effects: &[],
      clears_poison: false,
      remainder: None,
    }),
    use_kind: ItemUse::Eat,
    ..ItemRow::BASE
  },
  // [L2649] Cooked Beef 8 / 0.8.
  ItemRow {
    kind: ItemKind::Food(FoodKind::CookedBeef),
    name: "cooked_beef",
    display_name: "Cooked Beef",
    food: Some(FoodDef {
      nutrition: 8,
      saturation_modifier: 0.8,
      always_edible: false,
      eat_ticks: 32,
      effects: &[],
      clears_poison: false,
      remainder: None,
    }),
    use_kind: ItemUse::Eat,
    ..ItemRow::BASE
  },
  // [L2650] Beetroot 1 / 0.6.
  ItemRow {
    kind: ItemKind::Food(FoodKind::Beetroot),
    name: "beetroot",
    display_name: "Beetroot",
    food: Some(FoodDef {
      nutrition: 1,
      saturation_modifier: 0.6,
      always_edible: false,
      eat_ticks: 32,
      effects: &[],
      clears_poison: false,
      remainder: None,
    }),
    use_kind: ItemUse::Eat,
    ..ItemRow::BASE
  },
  // [L2651][L2367][L2390] Beetroot Soup 6 / 0.6; stack 1; Bowl.
  ItemRow {
    kind: ItemKind::Food(FoodKind::BeetrootSoup),
    name: "beetroot_soup",
    display_name: "Beetroot Soup",
    max_stack: 1,
    food: Some(FoodDef {
      nutrition: 6,
      saturation_modifier: 0.6,
      always_edible: false,
      eat_ticks: 32,
      effects: &[],
      clears_poison: false,
      remainder: Some(ItemKind::Bowl),
    }),
    use_kind: ItemUse::Eat,
    ..ItemRow::BASE
  },
  // [L2652] Bread 5 / 0.6.
  ItemRow {
    kind: ItemKind::Food(FoodKind::Bread),
    name: "bread",
    display_name: "Bread",
    food: Some(FoodDef {
      nutrition: 5,
      saturation_modifier: 0.6,
      always_edible: false,
      eat_ticks: 32,
      effects: &[],
      clears_poison: false,
      remainder: None,
    }),
    use_kind: ItemUse::Eat,
    ..ItemRow::BASE
  },
  // [L2653] Carrot 3 / 0.6; places Carrots (APPROX, L1689).
  ItemRow {
    kind: ItemKind::Food(FoodKind::Carrot),
    name: "carrot",
    display_name: "Carrot",
    places: Some(BlockKind::Crop(CropKind::Carrots)),
    food: Some(FoodDef {
      nutrition: 3,
      saturation_modifier: 0.6,
      always_edible: false,
      eat_ticks: 32,
      effects: &[],
      clears_poison: false,
      remainder: None,
    }),
    use_kind: ItemUse::Eat,
    ..ItemRow::BASE
  },
  // [L2654][L2691] Chicken (raw) 2 / 0.3; Hunger I, 30 percent.
  ItemRow {
    kind: ItemKind::Food(FoodKind::Chicken),
    name: "chicken",
    display_name: "Chicken (raw)",
    food: Some(FoodDef {
      nutrition: 2,
      saturation_modifier: 0.3,
      always_edible: false,
      eat_ticks: 32,
      effects: &[FoodEffect {
        effect: StatusEffect::Hunger,
        amplifier: 0,
        ticks: 600,
        chance: 0.3,
      }],
      clears_poison: false,
      remainder: None,
    }),
    use_kind: ItemUse::Eat,
    ..ItemRow::BASE
  },
  // [L2655] Cooked Chicken 6 / 0.6.
  ItemRow {
    kind: ItemKind::Food(FoodKind::CookedChicken),
    name: "cooked_chicken",
    display_name: "Cooked Chicken",
    food: Some(FoodDef {
      nutrition: 6,
      saturation_modifier: 0.6,
      always_edible: false,
      eat_ticks: 32,
      effects: &[],
      clears_poison: false,
      remainder: None,
    }),
    use_kind: ItemUse::Eat,
    ..ItemRow::BASE
  },
  // [L2656][L2694] Chorus Fruit 4 / 0.3; always edible.
  ItemRow {
    kind: ItemKind::Food(FoodKind::ChorusFruit),
    name: "chorus_fruit",
    display_name: "Chorus Fruit",
    food: Some(FoodDef {
      nutrition: 4,
      saturation_modifier: 0.3,
      always_edible: true,
      eat_ticks: 32,
      effects: &[],
      clears_poison: false,
      remainder: None,
    }),
    use_kind: ItemUse::Eat,
    ..ItemRow::BASE
  },
  // [L2657] Cod (raw) 2 / 0.1.
  ItemRow {
    kind: ItemKind::Food(FoodKind::Cod),
    name: "cod",
    display_name: "Cod (raw)",
    food: Some(FoodDef {
      nutrition: 2,
      saturation_modifier: 0.1,
      always_edible: false,
      eat_ticks: 32,
      effects: &[],
      clears_poison: false,
      remainder: None,
    }),
    use_kind: ItemUse::Eat,
    ..ItemRow::BASE
  },
  // [L2658] Cooked Cod 5 / 0.6.
  ItemRow {
    kind: ItemKind::Food(FoodKind::CookedCod),
    name: "cooked_cod",
    display_name: "Cooked Cod",
    food: Some(FoodDef {
      nutrition: 5,
      saturation_modifier: 0.6,
      always_edible: false,
      eat_ticks: 32,
      effects: &[],
      clears_poison: false,
      remainder: None,
    }),
    use_kind: ItemUse::Eat,
    ..ItemRow::BASE
  },
  // [L2659] Cookie 2 / 0.1.
  ItemRow {
    kind: ItemKind::Food(FoodKind::Cookie),
    name: "cookie",
    display_name: "Cookie",
    food: Some(FoodDef {
      nutrition: 2,
      saturation_modifier: 0.1,
      always_edible: false,
      eat_ticks: 32,
      effects: &[],
      clears_poison: false,
      remainder: None,
    }),
    use_kind: ItemUse::Eat,
    ..ItemRow::BASE
  },
  // [L2660] Dried Kelp 1 / 0.3; eats in 16 ticks.
  ItemRow {
    kind: ItemKind::Food(FoodKind::DriedKelp),
    name: "dried_kelp",
    display_name: "Dried Kelp",
    food: Some(FoodDef {
      nutrition: 1,
      saturation_modifier: 0.3,
      always_edible: false,
      eat_ticks: 16,
      effects: &[],
      clears_poison: false,
      remainder: None,
    }),
    use_kind: ItemUse::Eat,
    ..ItemRow::BASE
  },
  // [L2661][L2689] Enchanted Golden Apple 4 / 1.2; Rare; chance APPROX.
  ItemRow {
    kind: ItemKind::Food(FoodKind::EnchantedGoldenApple),
    name: "enchanted_golden_apple",
    display_name: "Enchanted Golden Apple",
    rarity: Rarity::Rare,
    food: Some(FoodDef {
      nutrition: 4,
      saturation_modifier: 1.2,
      always_edible: true,
      eat_ticks: 32,
      effects: &[
        FoodEffect {
          effect: StatusEffect::Regeneration,
          amplifier: 1,
          ticks: 400,
          chance: 1.0,
        },
        FoodEffect {
          effect: StatusEffect::Resistance,
          amplifier: 0,
          ticks: 6000,
          chance: 1.0,
        },
        FoodEffect {
          effect: StatusEffect::FireResistance,
          amplifier: 0,
          ticks: 6000,
          chance: 1.0,
        },
        FoodEffect {
          effect: StatusEffect::Absorption,
          amplifier: 3,
          ticks: 2400,
          chance: 1.0,
        },
      ],
      clears_poison: false,
      remainder: None,
    }),
    use_kind: ItemUse::Eat,
    ..ItemRow::BASE
  },
  // [L2662][L2688] Golden Apple 4 / 1.2; always; chance APPROX.
  ItemRow {
    kind: ItemKind::Food(FoodKind::GoldenApple),
    name: "golden_apple",
    display_name: "Golden Apple",
    food: Some(FoodDef {
      nutrition: 4,
      saturation_modifier: 1.2,
      always_edible: true,
      eat_ticks: 32,
      effects: &[
        FoodEffect {
          effect: StatusEffect::Regeneration,
          amplifier: 1,
          ticks: 100,
          chance: 1.0,
        },
        FoodEffect {
          effect: StatusEffect::Absorption,
          amplifier: 0,
          ticks: 2400,
          chance: 1.0,
        },
      ],
      clears_poison: false,
      remainder: None,
    }),
    use_kind: ItemUse::Eat,
    ..ItemRow::BASE
  },
  // [L2663] Golden Carrot 6 / 1.2.
  ItemRow {
    kind: ItemKind::Food(FoodKind::GoldenCarrot),
    name: "golden_carrot",
    display_name: "Golden Carrot",
    food: Some(FoodDef {
      nutrition: 6,
      saturation_modifier: 1.2,
      always_edible: false,
      eat_ticks: 32,
      effects: &[],
      clears_poison: false,
      remainder: None,
    }),
    use_kind: ItemUse::Eat,
    ..ItemRow::BASE
  },
  // [L2664][L2366][L2389][L2390] Honey Bottle 6 / 0.1; 2.0 s.
  ItemRow {
    kind: ItemKind::Food(FoodKind::HoneyBottle),
    name: "honey_bottle",
    display_name: "Honey Bottle",
    max_stack: 16,
    craft_remainder: Some(ItemKind::GlassBottle),
    food: Some(FoodDef {
      nutrition: 6,
      saturation_modifier: 0.1,
      always_edible: true,
      eat_ticks: 40,
      effects: &[],
      clears_poison: true,
      remainder: Some(ItemKind::GlassBottle),
    }),
    use_kind: ItemUse::Eat,
    ..ItemRow::BASE
  },
  // [L2665] Melon Slice 2 / 0.3.
  ItemRow {
    kind: ItemKind::Food(FoodKind::MelonSlice),
    name: "melon_slice",
    display_name: "Melon Slice",
    food: Some(FoodDef {
      nutrition: 2,
      saturation_modifier: 0.3,
      always_edible: false,
      eat_ticks: 32,
      effects: &[],
      clears_poison: false,
      remainder: None,
    }),
    use_kind: ItemUse::Eat,
    ..ItemRow::BASE
  },
  // [L2666][L2367][L2390] Mushroom Stew 6 / 0.6; stack 1; Bowl.
  ItemRow {
    kind: ItemKind::Food(FoodKind::MushroomStew),
    name: "mushroom_stew",
    display_name: "Mushroom Stew",
    max_stack: 1,
    food: Some(FoodDef {
      nutrition: 6,
      saturation_modifier: 0.6,
      always_edible: false,
      eat_ticks: 32,
      effects: &[],
      clears_poison: false,
      remainder: Some(ItemKind::Bowl),
    }),
    use_kind: ItemUse::Eat,
    ..ItemRow::BASE
  },
  // [L2667] Mutton (raw) 2 / 0.3.
  ItemRow {
    kind: ItemKind::Food(FoodKind::Mutton),
    name: "mutton",
    display_name: "Mutton (raw)",
    food: Some(FoodDef {
      nutrition: 2,
      saturation_modifier: 0.3,
      always_edible: false,
      eat_ticks: 32,
      effects: &[],
      clears_poison: false,
      remainder: None,
    }),
    use_kind: ItemUse::Eat,
    ..ItemRow::BASE
  },
  // [L2668] Cooked Mutton 6 / 0.8.
  ItemRow {
    kind: ItemKind::Food(FoodKind::CookedMutton),
    name: "cooked_mutton",
    display_name: "Cooked Mutton",
    food: Some(FoodDef {
      nutrition: 6,
      saturation_modifier: 0.8,
      always_edible: false,
      eat_ticks: 32,
      effects: &[],
      clears_poison: false,
      remainder: None,
    }),
    use_kind: ItemUse::Eat,
    ..ItemRow::BASE
  },
  // [L2669][L2691] Poisonous Potato 2 / 0.3; Poison I, 60 percent.
  ItemRow {
    kind: ItemKind::Food(FoodKind::PoisonousPotato),
    name: "poisonous_potato",
    display_name: "Poisonous Potato",
    food: Some(FoodDef {
      nutrition: 2,
      saturation_modifier: 0.3,
      always_edible: false,
      eat_ticks: 32,
      effects: &[FoodEffect {
        effect: StatusEffect::Poison,
        amplifier: 0,
        ticks: 100,
        chance: 0.6,
      }],
      clears_poison: false,
      remainder: None,
    }),
    use_kind: ItemUse::Eat,
    ..ItemRow::BASE
  },
  // [L2670] Porkchop (raw) 3 / 0.3.
  ItemRow {
    kind: ItemKind::Food(FoodKind::Porkchop),
    name: "porkchop",
    display_name: "Porkchop (raw)",
    food: Some(FoodDef {
      nutrition: 3,
      saturation_modifier: 0.3,
      always_edible: false,
      eat_ticks: 32,
      effects: &[],
      clears_poison: false,
      remainder: None,
    }),
    use_kind: ItemUse::Eat,
    ..ItemRow::BASE
  },
  // [L2671] Cooked Porkchop 8 / 0.8.
  ItemRow {
    kind: ItemKind::Food(FoodKind::CookedPorkchop),
    name: "cooked_porkchop",
    display_name: "Cooked Porkchop",
    food: Some(FoodDef {
      nutrition: 8,
      saturation_modifier: 0.8,
      always_edible: false,
      eat_ticks: 32,
      effects: &[],
      clears_poison: false,
      remainder: None,
    }),
    use_kind: ItemUse::Eat,
    ..ItemRow::BASE
  },
  // [L2672] Potato 1 / 0.3; places Potatoes (APPROX, L1689).
  ItemRow {
    kind: ItemKind::Food(FoodKind::Potato),
    name: "potato",
    display_name: "Potato",
    places: Some(BlockKind::Crop(CropKind::Potatoes)),
    food: Some(FoodDef {
      nutrition: 1,
      saturation_modifier: 0.3,
      always_edible: false,
      eat_ticks: 32,
      effects: &[],
      clears_poison: false,
      remainder: None,
    }),
    use_kind: ItemUse::Eat,
    ..ItemRow::BASE
  },
  // [L2673][L2690] Pufferfish 1 / 0.1; chance APPROX.
  ItemRow {
    kind: ItemKind::Food(FoodKind::Pufferfish),
    name: "pufferfish",
    display_name: "Pufferfish",
    food: Some(FoodDef {
      nutrition: 1,
      saturation_modifier: 0.1,
      always_edible: false,
      eat_ticks: 32,
      effects: &[
        FoodEffect {
          effect: StatusEffect::Poison,
          amplifier: 1,
          ticks: 1200,
          chance: 1.0,
        },
        FoodEffect {
          effect: StatusEffect::Hunger,
          amplifier: 2,
          ticks: 300,
          chance: 1.0,
        },
        FoodEffect {
          effect: StatusEffect::Nausea,
          amplifier: 0,
          ticks: 300,
          chance: 1.0,
        },
      ],
      clears_poison: false,
      remainder: None,
    }),
    use_kind: ItemUse::Eat,
    ..ItemRow::BASE
  },
  // [L2674] Pumpkin Pie 8 / 0.3.
  ItemRow {
    kind: ItemKind::Food(FoodKind::PumpkinPie),
    name: "pumpkin_pie",
    display_name: "Pumpkin Pie",
    food: Some(FoodDef {
      nutrition: 8,
      saturation_modifier: 0.3,
      always_edible: false,
      eat_ticks: 32,
      effects: &[],
      clears_poison: false,
      remainder: None,
    }),
    use_kind: ItemUse::Eat,
    ..ItemRow::BASE
  },
  // [L2675] Rabbit (raw) 3 / 0.3.
  ItemRow {
    kind: ItemKind::Food(FoodKind::Rabbit),
    name: "rabbit",
    display_name: "Rabbit (raw)",
    food: Some(FoodDef {
      nutrition: 3,
      saturation_modifier: 0.3,
      always_edible: false,
      eat_ticks: 32,
      effects: &[],
      clears_poison: false,
      remainder: None,
    }),
    use_kind: ItemUse::Eat,
    ..ItemRow::BASE
  },
  // [L2676] Cooked Rabbit 5 / 0.6.
  ItemRow {
    kind: ItemKind::Food(FoodKind::CookedRabbit),
    name: "cooked_rabbit",
    display_name: "Cooked Rabbit",
    food: Some(FoodDef {
      nutrition: 5,
      saturation_modifier: 0.6,
      always_edible: false,
      eat_ticks: 32,
      effects: &[],
      clears_poison: false,
      remainder: None,
    }),
    use_kind: ItemUse::Eat,
    ..ItemRow::BASE
  },
  // [L2677][L2367][L2390] Rabbit Stew 10 / 0.6; stack 1; Bowl.
  ItemRow {
    kind: ItemKind::Food(FoodKind::RabbitStew),
    name: "rabbit_stew",
    display_name: "Rabbit Stew",
    max_stack: 1,
    food: Some(FoodDef {
      nutrition: 10,
      saturation_modifier: 0.6,
      always_edible: false,
      eat_ticks: 32,
      effects: &[],
      clears_poison: false,
      remainder: Some(ItemKind::Bowl),
    }),
    use_kind: ItemUse::Eat,
    ..ItemRow::BASE
  },
  // [L2678][L2691] Rotten Flesh 4 / 0.1; Hunger I, 80 percent.
  ItemRow {
    kind: ItemKind::Food(FoodKind::RottenFlesh),
    name: "rotten_flesh",
    display_name: "Rotten Flesh",
    food: Some(FoodDef {
      nutrition: 4,
      saturation_modifier: 0.1,
      always_edible: false,
      eat_ticks: 32,
      effects: &[FoodEffect {
        effect: StatusEffect::Hunger,
        amplifier: 0,
        ticks: 600,
        chance: 0.8,
      }],
      clears_poison: false,
      remainder: None,
    }),
    use_kind: ItemUse::Eat,
    ..ItemRow::BASE
  },
  // [L2679] Salmon (raw) 2 / 0.1.
  ItemRow {
    kind: ItemKind::Food(FoodKind::Salmon),
    name: "salmon",
    display_name: "Salmon (raw)",
    food: Some(FoodDef {
      nutrition: 2,
      saturation_modifier: 0.1,
      always_edible: false,
      eat_ticks: 32,
      effects: &[],
      clears_poison: false,
      remainder: None,
    }),
    use_kind: ItemUse::Eat,
    ..ItemRow::BASE
  },
  // [L2680] Cooked Salmon 6 / 0.8.
  ItemRow {
    kind: ItemKind::Food(FoodKind::CookedSalmon),
    name: "cooked_salmon",
    display_name: "Cooked Salmon",
    food: Some(FoodDef {
      nutrition: 6,
      saturation_modifier: 0.8,
      always_edible: false,
      eat_ticks: 32,
      effects: &[],
      clears_poison: false,
      remainder: None,
    }),
    use_kind: ItemUse::Eat,
    ..ItemRow::BASE
  },
  // [L2681][L2691] Spider Eye 2 / 0.8; Poison I, always.
  ItemRow {
    kind: ItemKind::Food(FoodKind::SpiderEye),
    name: "spider_eye",
    display_name: "Spider Eye",
    food: Some(FoodDef {
      nutrition: 2,
      saturation_modifier: 0.8,
      always_edible: false,
      eat_ticks: 32,
      effects: &[FoodEffect {
        effect: StatusEffect::Poison,
        amplifier: 0,
        ticks: 100,
        chance: 1.0,
      }],
      clears_poison: false,
      remainder: None,
    }),
    use_kind: ItemUse::Eat,
    ..ItemRow::BASE
  },
  // [L2682][L2367][L2390] Suspicious Stew 6 / 0.6; always; stack 1.
  ItemRow {
    kind: ItemKind::Food(FoodKind::SuspiciousStew),
    name: "suspicious_stew",
    display_name: "Suspicious Stew",
    max_stack: 1,
    food: Some(FoodDef {
      nutrition: 6,
      saturation_modifier: 0.6,
      always_edible: true,
      eat_ticks: 32,
      effects: &[],
      clears_poison: false,
      remainder: Some(ItemKind::Bowl),
    }),
    use_kind: ItemUse::Eat,
    ..ItemRow::BASE
  },
  // [L2683][L1687] Sweet Berries 2 / 0.1; they plant a Sweet Berry Bush.
  ItemRow {
    kind: ItemKind::Food(FoodKind::SweetBerries),
    name: "sweet_berries",
    display_name: "Sweet Berries",
    places: Some(BlockKind::SweetBerryBush),
    food: Some(FoodDef {
      nutrition: 2,
      saturation_modifier: 0.1,
      always_edible: false,
      eat_ticks: 32,
      effects: &[],
      clears_poison: false,
      remainder: None,
    }),
    use_kind: ItemUse::Eat,
    ..ItemRow::BASE
  },
  // [L2684] Glow Berries 2 / 0.1.
  ItemRow {
    kind: ItemKind::Food(FoodKind::GlowBerries),
    name: "glow_berries",
    display_name: "Glow Berries",
    food: Some(FoodDef {
      nutrition: 2,
      saturation_modifier: 0.1,
      always_edible: false,
      eat_ticks: 32,
      effects: &[],
      clears_poison: false,
      remainder: None,
    }),
    use_kind: ItemUse::Eat,
    ..ItemRow::BASE
  },
  // [L2685] Tropical Fish 1 / 0.1.
  ItemRow {
    kind: ItemKind::Food(FoodKind::TropicalFish),
    name: "tropical_fish",
    display_name: "Tropical Fish",
    food: Some(FoodDef {
      nutrition: 1,
      saturation_modifier: 0.1,
      always_edible: false,
      eat_ticks: 32,
      effects: &[],
      clears_poison: false,
      remainder: None,
    }),
    use_kind: ItemUse::Eat,
    ..ItemRow::BASE
  },
];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
