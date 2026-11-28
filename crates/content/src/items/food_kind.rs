//! FoodKind: the edible items (Spec 6.8.3).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One row of the food table of Spec 6.8.3 (L2642-L2686).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FoodKind {
  /// Apple.
  Apple,
  /// Baked Potato.
  BakedPotato,
  /// Raw Beef.
  Beef,
  /// Steak.
  CookedBeef,
  /// Beetroot.
  Beetroot,
  /// Beetroot Soup.
  BeetrootSoup,
  /// Bread.
  Bread,
  /// Carrot.
  Carrot,
  /// Raw Chicken.
  Chicken,
  /// Cooked Chicken.
  CookedChicken,
  /// Chorus Fruit (R30).
  ChorusFruit,
  /// Raw Cod (R30).
  Cod,
  /// Cooked Cod.
  CookedCod,
  /// Cookie.
  Cookie,
  /// Dried Kelp.
  DriedKelp,
  /// Enchanted Golden Apple.
  EnchantedGoldenApple,
  /// Golden Apple.
  GoldenApple,
  /// Golden Carrot.
  GoldenCarrot,
  /// Honey Bottle (R30).
  HoneyBottle,
  /// Melon Slice.
  MelonSlice,
  /// Mushroom Stew.
  MushroomStew,
  /// Raw Mutton.
  Mutton,
  /// Cooked Mutton.
  CookedMutton,
  /// Poisonous Potato.
  PoisonousPotato,
  /// Raw Porkchop.
  Porkchop,
  /// Cooked Porkchop.
  CookedPorkchop,
  /// Potato.
  Potato,
  /// Pufferfish.
  Pufferfish,
  /// Pumpkin Pie.
  PumpkinPie,
  /// Raw Rabbit.
  Rabbit,
  /// Cooked Rabbit.
  CookedRabbit,
  /// Rabbit Stew.
  RabbitStew,
  /// Rotten Flesh.
  RottenFlesh,
  /// Raw Salmon (R30).
  Salmon,
  /// Cooked Salmon.
  CookedSalmon,
  /// Spider Eye.
  SpiderEye,
  /// Suspicious Stew (R23).
  SuspiciousStew,
  /// Sweet Berries.
  SweetBerries,
  /// Glow Berries.
  GlowBerries,
  /// Tropical Fish.
  TropicalFish,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl FoodKind {
  /// Every member in declaration order.
  pub const ALL: [FoodKind; 40] = [
    FoodKind::Apple,
    FoodKind::BakedPotato,
    FoodKind::Beef,
    FoodKind::CookedBeef,
    FoodKind::Beetroot,
    FoodKind::BeetrootSoup,
    FoodKind::Bread,
    FoodKind::Carrot,
    FoodKind::Chicken,
    FoodKind::CookedChicken,
    FoodKind::ChorusFruit,
    FoodKind::Cod,
    FoodKind::CookedCod,
    FoodKind::Cookie,
    FoodKind::DriedKelp,
    FoodKind::EnchantedGoldenApple,
    FoodKind::GoldenApple,
    FoodKind::GoldenCarrot,
    FoodKind::HoneyBottle,
    FoodKind::MelonSlice,
    FoodKind::MushroomStew,
    FoodKind::Mutton,
    FoodKind::CookedMutton,
    FoodKind::PoisonousPotato,
    FoodKind::Porkchop,
    FoodKind::CookedPorkchop,
    FoodKind::Potato,
    FoodKind::Pufferfish,
    FoodKind::PumpkinPie,
    FoodKind::Rabbit,
    FoodKind::CookedRabbit,
    FoodKind::RabbitStew,
    FoodKind::RottenFlesh,
    FoodKind::Salmon,
    FoodKind::CookedSalmon,
    FoodKind::SpiderEye,
    FoodKind::SuspiciousStew,
    FoodKind::SweetBerries,
    FoodKind::GlowBerries,
    FoodKind::TropicalFish,
  ];

  /// The snake_case name used in block and item names.
  pub fn name(self) -> &'static str {
    match self {
      FoodKind::Apple => "apple",
      FoodKind::BakedPotato => "baked_potato",
      FoodKind::Beef => "beef",
      FoodKind::CookedBeef => "cooked_beef",
      FoodKind::Beetroot => "beetroot",
      FoodKind::BeetrootSoup => "beetroot_soup",
      FoodKind::Bread => "bread",
      FoodKind::Carrot => "carrot",
      FoodKind::Chicken => "chicken",
      FoodKind::CookedChicken => "cooked_chicken",
      FoodKind::ChorusFruit => "chorus_fruit",
      FoodKind::Cod => "cod",
      FoodKind::CookedCod => "cooked_cod",
      FoodKind::Cookie => "cookie",
      FoodKind::DriedKelp => "dried_kelp",
      FoodKind::EnchantedGoldenApple => "enchanted_golden_apple",
      FoodKind::GoldenApple => "golden_apple",
      FoodKind::GoldenCarrot => "golden_carrot",
      FoodKind::HoneyBottle => "honey_bottle",
      FoodKind::MelonSlice => "melon_slice",
      FoodKind::MushroomStew => "mushroom_stew",
      FoodKind::Mutton => "mutton",
      FoodKind::CookedMutton => "cooked_mutton",
      FoodKind::PoisonousPotato => "poisonous_potato",
      FoodKind::Porkchop => "porkchop",
      FoodKind::CookedPorkchop => "cooked_porkchop",
      FoodKind::Potato => "potato",
      FoodKind::Pufferfish => "pufferfish",
      FoodKind::PumpkinPie => "pumpkin_pie",
      FoodKind::Rabbit => "rabbit",
      FoodKind::CookedRabbit => "cooked_rabbit",
      FoodKind::RabbitStew => "rabbit_stew",
      FoodKind::RottenFlesh => "rotten_flesh",
      FoodKind::Salmon => "salmon",
      FoodKind::CookedSalmon => "cooked_salmon",
      FoodKind::SpiderEye => "spider_eye",
      FoodKind::SuspiciousStew => "suspicious_stew",
      FoodKind::SweetBerries => "sweet_berries",
      FoodKind::GlowBerries => "glow_berries",
      FoodKind::TropicalFish => "tropical_fish",
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
