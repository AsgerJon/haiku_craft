//! ChestLoot: which loot table fills a chest that generation placed.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::ShipStock;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The loot a chest placed by generation holds, named by its structure
/// (Spec 3.14.4, L1372).
///
/// Generation cannot roll loot, since the loot tables live above the
/// generator. It records the name here, and the session fills the chest
/// once the chunk is decorated (R572).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChestLoot {
  /// The igloo chest: 2 to 8 picks and one Golden Apple (Spec 3.14.4,
  /// L1372).
  Igloo,
  /// The Buried Treasure chest: one Heart of the Sea and picks from its
  /// list [L1377] (R352).
  BuriedTreasure,
  /// The monster room chest (R352). The spec names no items for it
  /// [L884], so its table is our own (APPROX, R578).
  MonsterRoom,
  /// A Desert Pyramid chest: each of the four chests gets this table, of
  /// 2 to 4 picks, 4 picks of 1 to 8, and a roll of nothing [L1363]
  /// (R353). The Swamp Hut has no chest, so it has no variant.
  DesertPyramid,
  /// A Jungle Temple chest: each of the main and hidden chests gets this
  /// table, of 2 to 6 picks and a roll of nothing [L1366] (R353).
  JungleTemple,
  /// The Shipwreck's supply chest: 3 to 10 picks and two rolls of nothing
  /// [L1380] (R354). The spec names one kind of chest per table, so each
  /// kind of chest of a ship has its own variant.
  ShipwreckSupply,
  /// The Shipwreck's map chest: 3 picks and two rolls of nothing [L1380]
  /// (R354).
  ShipwreckMap,
  /// The Shipwreck's treasure chest: 3 to 6 picks, 2 to 5 picks and two
  /// rolls of nothing [L1380] (R354).
  ShipwreckTreasure,
  /// A Ruined Portal chest: 4 to 8 picks, then one roll of nothing or a
  /// Lodestone [L1402] (R356). Every portal variant names this one table.
  RuinedPortal,
  /// A Nether Fortress chest, from the Nether Bridge table [L1340] (R356).
  NetherBridge,
  /// A Bastion Remnant chest of the housing layout: the Other table
  /// [L1333] (R356).
  BastionOther,
  /// A Bastion Remnant chest of the bridge layout: the Bridge table [L1334]
  /// (R356).
  BastionBridge,
  /// A Bastion Remnant chest of the hoglin stable: the Hoglin stable table
  /// [L1335] (R356).
  BastionHoglinStable,
  /// A Bastion Remnant chest of the treasure room: the Treasure table
  /// [L1336] (R356).
  BastionTreasure,
  /// A small Ocean Ruin chest: 2 to 8 picks and one pick of the armour
  /// list [L1383] (R354).
  OceanRuinSmall,
  /// A big Ocean Ruin chest: the small table with a Golden Apple added
  /// [L1383] (R354).
  OceanRuinBig,
  /// A Mineshaft chest, of the Mineshaft or the Mesa Mineshaft: 1 pick,
  /// 2 to 4 picks and 3 torches [L1358] (R355). Every chest of a mineshaft
  /// takes this one table.
  Mineshaft,
  /// A Stronghold corridor chest: 2 to 3 picks, then a roll of nothing
  /// [L1348] (R355). The Eye Armor Trim is a gap.
  StrongholdCorridor,
  /// A Stronghold crossing chest: 1 to 4 picks [L1348] (R355).
  StrongholdCrossing,
  /// A Stronghold library chest: 2 to 10 picks of books and paper [L1348]
  /// (R355).
  StrongholdLibrary,
  /// A plains house chest: 3 to 8 picks, then one roll of a Bundle or
  /// nothing [L1180] (R357). The Bundle is a gap.
  VillagePlainsHouse,
  /// A desert house chest, the house table of the desert [L1176] (R357).
  VillageDesertHouse,
  /// A savanna house chest, the house table of the savanna [L1181] (R357).
  VillageSavannaHouse,
  /// A snowy house chest, the house table of the snowy village [L1183]
  /// (R357).
  VillageSnowyHouse,
  /// A taiga house chest, the house table of the taiga [L1184] (R357).
  VillageTaigaHouse,
  /// An armorer's chest, of snowy villages only [L1173] (R357).
  VillageArmorer,
  /// A butcher's chest [L1174] (R357).
  VillageButcher,
  /// A cartographer's chest: 1 to 5 picks, then one roll of a Bundle or
  /// nothing [L1175] (R357). The Bundle is a gap.
  VillageCartographer,
  /// A fisher's chest [L1177] (R357).
  VillageFisher,
  /// A fletcher's chest [L1178] (R357).
  VillageFletcher,
  /// A mason's chest [L1179] (R357).
  VillageMason,
  /// A shepherd's chest, of snowy villages only [L1182] (R357).
  VillageShepherd,
  /// A tannery's chest [L1185] (R357).
  VillageTannery,
  /// A temple chest [L1186] (R357).
  VillageTemple,
  /// A tool smith's chest [L1187] (R357).
  VillageToolsmith,
  /// A weaponsmith's chest [L1188] (R357).
  VillageWeaponsmith,
  /// A Pillager Outpost tower chest: crops and stock, 1 to 3 Dark Oak Logs,
  /// and 2 to 3 picks of string, arrow and iron [L1200] (R358). The
  /// Bottle o' Enchanting, Tripwire Hook and Enchanted Book are gaps.
  PillagerOutpost,
  /// An Abandoned Camp's common chest: 4 to 6 picks, 2 picks of gear, and
  /// no locator map [L1212] (R358). Maps, Compass, Fishing Rod, Lead,
  /// Bundle and Saddle are gaps.
  AbandonedCampChest,
  /// An Abandoned Camp's barrel, of the barrel camps and of each tent
  /// [L1214] (R358). The Bundle, Straw Bed and Fishing Rod are gaps.
  AbandonedCampBarrel,
  /// An Abandoned Camp's hidden copper chest, of the special camps [L1213]
  /// (R358). The potions and the map are gaps.
  AbandonedCampSecret,
  /// A Trial Chamber entrance chest: 2 to 3 picks [L1247] (R358). The Trial
  /// Key is a gap.
  TrialChamberEntrance,
  /// A Trial Chamber supply chest: 3 to 5 picks [L1248] (R358). The tipped
  /// arrows, potions and damaged Stone Pickaxe are gaps.
  TrialChamberSupply,
  /// A Trial Chamber corridor chest: 1 to 3 picks [L1249] (R358). The
  /// enchanted Iron Axe is plain. The Bamboo Hanging Sign is listed (R374).
  TrialChamberCorridor,
  /// A Trial Chamber intersection chest: 1 to 3 picks [L1250] (R358).
  TrialChamberIntersection,
  /// A Trial Chamber intersection barrel: 1 to 3 picks [L1251] (R358).
  TrialChamberIntersectionBarrel,
  /// A Trial Chamber corridor dispenser: 1 pick of Arrow, 4 to 8 [L1252]
  /// (R359). The count of the spec's "Arrow (4 to 8)" is the pick's count.
  TrialChamberCorridorDispenser,
  /// A Trial Chamber chamber dispenser: 1 pick of Water Bucket (4), Arrow
  /// (4), Snowball (6) or Egg (2) [L1253] (R359). The Fire Charge and the
  /// potions are gaps, so they are dropped.
  TrialChamberChamberDispenser,
  /// An Ancient City's main chest: 5 to 10 picks by weight [L1223] (R358).
  /// Its enchanted gear is plain and its discs and books are gaps.
  AncientCity,
  /// An Ancient City's ice box chest: 4 to 10 picks [L1223] (R358).
  AncientCityIceBox,
  /// A Woodland Mansion chest: three pools of picks [L1407] (R358). The
  /// discs, Lead, Enchanted Book and Vex Armor Trim are gaps.
  WoodlandMansion,
  /// The chest in the hold of an End ship: the picks of an End City
  /// chest and one Elytra [L1410] (R567). The spec keeps the Elytra in
  /// an item frame, which is a gap, so the chest holds it.
  EndShip,
  /// A chest, a barrel or a lectern of a great End ship or of the house at
  /// her harbour, with the stock named (R600).
  Ship(ShipStock),
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
