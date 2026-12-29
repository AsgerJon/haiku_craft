//! ShipStock: what a container of an End ship or of the house at her
//! harbour holds at first (docs/end_ship_design.md, 7.2 and 14; R600), of
//! the same house in the dream (R616), and of the town and the towers of the
//! dragon (docs/dragon_design.md, 9.2; R642).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// What a chest, a barrel or a lectern of an End ship or of the house holds
/// at first. The contents stand in section 14 of the design.
///
/// The contents are our own (APPROX, R600). They are fixed and not rolled,
/// but for `Chart`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ShipStock {
  /// The chest on the left of the loom: Chorus Fruit in every slot.
  Fruit,
  /// The chest on the right of the loom: five worn Elytras.
  WornWings,
  /// The chest of the master's cabin.
  Master,
  /// The chest beside the map of the chart hall: the picks of an End City
  /// chest, without the Elytra.
  Chart,
  /// The chest of the sail locker.
  SailLocker,
  /// The chest of the one who wrote letters, in the third port cabin.
  Letters,
  /// The chest of the cook, in the second starboard cabin.
  Cook,
  /// The aft barrel of the galley.
  GalleyBread,
  /// The forward barrel of the galley.
  GalleyCarrot,
  /// The barrel of the stores.
  Stores,
  /// The port barrel of the hold.
  HoldPearls,
  /// The starboard barrel of the hold.
  HoldDiamonds,
  /// The port barrel of the garden.
  GardenFull,
  /// The starboard barrel of the garden.
  GardenHalf,
  /// The lectern of the master's cabin, with the book "To Steer Her".
  ShipBook,
  /// The food chest of the house.
  HouseFood,
  /// The chest of gear of the house.
  HouseGear,
  /// The lectern of the house that holds the poem.
  HousePoem,
  /// The lectern of the house that holds the book about the bath.
  HouseBathBook,
  /// The bare lectern of the house.
  HouseBare,
  /// The lectern of the house in the dream that holds the book "The Aether"
  /// (docs/aether_design.md, 3.3; R616).
  AetherBook,
  /// The chest of the cloth loft at the harbour, with a worn Elytra (this
  /// and all that follow APPROX, R642).
  LoftChest,
  /// The chest of the cottage in which children lived.
  CottageChest,
  /// The first barrel of the baggage shed, which nobody came for.
  UnclaimedGold,
  /// The second one.
  UnclaimedBread,
  /// The barrel of the keeper of the lighthouse.
  KeeperBarrel,
  /// The lectern in the lookout of the harbour office, with the log.
  HarbourLog,
  /// The lectern on storey 8 of the Archive, with the Tally.
  Tally,
  /// The left chest of oil and wicks, on storey 6 of the Stack.
  OilLeft,
  /// The right one.
  OilRight,
  /// A barrel of arrows on the stage of the dragon, for one who has shot
  /// his away.
  Quiver,
  /// The lectern with the rule of the house, on the last floor before the
  /// crown of two towers.
  HouseRule,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
