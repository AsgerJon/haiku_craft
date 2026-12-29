//! MovingPart: what opens, shuts or clicks when it is worked, by the sound
//! that it makes (architecture R612).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{BlockKind, CopperStage, WoodType};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// How the owner's sound table names what a door and a lid do: when they
/// shut, and when they open.
const SWINGS: [&str; 2] = ["close", "open"];

/// How the table names what a button, a plate and a hook do: when they go
/// off, and when they come on.
const CLICKS: [&str; 2] = ["click_off", "click_on"];

/// The one event that a lever has in the table for both ways.
const LEVER_CLICKS: [&str; 2] = ["click", "click"];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A family of blocks that open and shut, or click on and off, with the same
/// sounds (Spec L6276, L6277; R612).
///
/// Each one names two events of the owner's sound table
/// (`textures/sounds/sound_volumes.json`), as `Sound` names one. They belong
/// to the volume group of the blocks (R609).
///
/// The ender chest has events in the table too. The game has none, so it is
/// not here.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MovingPart {
  /// A door of a tree wood other than Cherry.
  WoodDoor,
  /// A Crimson or Warped door.
  NetherWoodDoor,
  /// A Bamboo door.
  BambooDoor,
  /// A Cherry door.
  CherryDoor,
  /// A copper door in any stage, waxed or not.
  CopperDoor,
  /// The Iron Door.
  IronDoor,
  /// A trapdoor of a tree wood other than Cherry.
  WoodTrapdoor,
  /// A Crimson or Warped trapdoor.
  NetherWoodTrapdoor,
  /// A Bamboo trapdoor.
  BambooTrapdoor,
  /// A Cherry trapdoor.
  CherryTrapdoor,
  /// A copper trapdoor in any stage, waxed or not.
  CopperTrapdoor,
  /// The Iron Trapdoor.
  IronTrapdoor,
  /// A fence gate of a tree wood other than Cherry.
  WoodGate,
  /// A Crimson or Warped fence gate.
  NetherWoodGate,
  /// A Bamboo fence gate.
  BambooGate,
  /// A Cherry fence gate.
  CherryGate,
  /// A Chest, a Trapped Chest, or a Provision Chest.
  Chest,
  /// A Copper Chest that is plain or exposed.
  CopperChest,
  /// A weathered Copper Chest.
  WeatheredCopperChest,
  /// An oxidized Copper Chest.
  OxidizedCopperChest,
  /// A Barrel.
  Barrel,
  /// A Shulker Box of any colour.
  ShulkerBox,
  /// A Lever.
  Lever,
  /// A button of a tree wood other than Cherry.
  WoodButton,
  /// A Crimson or Warped button.
  NetherWoodButton,
  /// A Bamboo button.
  BambooButton,
  /// A Cherry button.
  CherryButton,
  /// A Stone or Polished Blackstone Button.
  StoneButton,
  /// A pressure plate of a tree wood other than Cherry.
  WoodPlate,
  /// A Crimson or Warped pressure plate.
  NetherWoodPlate,
  /// A Bamboo pressure plate.
  BambooPlate,
  /// A Cherry pressure plate.
  CherryPlate,
  /// A Stone or Polished Blackstone Pressure Plate.
  StonePlate,
  /// A light or heavy weighted pressure plate.
  MetalPlate,
  /// A Tripwire Hook.
  TripwireHook,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl MovingPart {
  /// Number of families, the length of `MovingPart::ALL`.
  pub const COUNT: usize = 35;

  /// Every family, in declaration order.
  pub const ALL: [MovingPart; MovingPart::COUNT] = [
    MovingPart::WoodDoor,
    MovingPart::NetherWoodDoor,
    MovingPart::BambooDoor,
    MovingPart::CherryDoor,
    MovingPart::CopperDoor,
    MovingPart::IronDoor,
    MovingPart::WoodTrapdoor,
    MovingPart::NetherWoodTrapdoor,
    MovingPart::BambooTrapdoor,
    MovingPart::CherryTrapdoor,
    MovingPart::CopperTrapdoor,
    MovingPart::IronTrapdoor,
    MovingPart::WoodGate,
    MovingPart::NetherWoodGate,
    MovingPart::BambooGate,
    MovingPart::CherryGate,
    MovingPart::Chest,
    MovingPart::CopperChest,
    MovingPart::WeatheredCopperChest,
    MovingPart::OxidizedCopperChest,
    MovingPart::Barrel,
    MovingPart::ShulkerBox,
    MovingPart::Lever,
    MovingPart::WoodButton,
    MovingPart::NetherWoodButton,
    MovingPart::BambooButton,
    MovingPart::CherryButton,
    MovingPart::StoneButton,
    MovingPart::WoodPlate,
    MovingPart::NetherWoodPlate,
    MovingPart::BambooPlate,
    MovingPart::CherryPlate,
    MovingPart::StonePlate,
    MovingPart::MetalPlate,
    MovingPart::TripwireHook,
  ];

  /// The distance in blocks beyond which none of these sounds is heard: no
  /// clip of the table carries farther at the volume it is played at. The
  /// clips of the chests carry 12.
  pub const REACH: f64 = 16.0;

  /// Position of this family in `ALL`.
  pub fn index(self) -> usize {
    self as usize
  }

  /// The family of a block kind, or `None` for a kind that neither opens nor
  /// clicks (R612).
  ///
  /// APPROX: the table has sounds for a plain, a weathered and an oxidized
  /// copper chest, and an exposed one takes those of the plain one. The
  /// Provision Chest is a block of our own and sounds as the chest that it
  /// looks like.
  pub fn of_kind(kind: BlockKind) -> Option<MovingPart> {
    use MovingPart as Part;
    let part = match kind {
      BlockKind::WoodDoor(wood) => match wood {
        WoodType::Crimson | WoodType::Warped => Part::NetherWoodDoor,
        WoodType::Bamboo => Part::BambooDoor,
        WoodType::Cherry => Part::CherryDoor,
        _ => Part::WoodDoor,
      },
      BlockKind::CopperDoor(_) | BlockKind::WaxedCopperDoor(_) => {
        Part::CopperDoor
      }
      BlockKind::IronDoor => Part::IronDoor,
      BlockKind::WoodTrapdoor(wood) => match wood {
        WoodType::Crimson | WoodType::Warped => Part::NetherWoodTrapdoor,
        WoodType::Bamboo => Part::BambooTrapdoor,
        WoodType::Cherry => Part::CherryTrapdoor,
        _ => Part::WoodTrapdoor,
      },
      BlockKind::CopperTrapdoor(_) | BlockKind::WaxedCopperTrapdoor(_) => {
        Part::CopperTrapdoor
      }
      BlockKind::IronTrapdoor => Part::IronTrapdoor,
      BlockKind::FenceGate(wood) => match wood {
        WoodType::Crimson | WoodType::Warped => Part::NetherWoodGate,
        WoodType::Bamboo => Part::BambooGate,
        WoodType::Cherry => Part::CherryGate,
        _ => Part::WoodGate,
      },
      BlockKind::Chest
      | BlockKind::TrappedChest
      | BlockKind::ProvisionChest => Part::Chest,
      BlockKind::CopperChest(stage) => match stage {
        CopperStage::Unaffected | CopperStage::Exposed => Part::CopperChest,
        CopperStage::Weathered => Part::WeatheredCopperChest,
        CopperStage::Oxidized => Part::OxidizedCopperChest,
      },
      BlockKind::Barrel => Part::Barrel,
      BlockKind::ShulkerBox | BlockKind::DyedShulkerBox(_) => {
        Part::ShulkerBox
      }
      BlockKind::Lever => Part::Lever,
      BlockKind::WoodButton(wood) => match wood {
        WoodType::Crimson | WoodType::Warped => Part::NetherWoodButton,
        WoodType::Bamboo => Part::BambooButton,
        WoodType::Cherry => Part::CherryButton,
        _ => Part::WoodButton,
      },
      BlockKind::StoneButton | BlockKind::PolishedBlackstoneButton => {
        Part::StoneButton
      }
      BlockKind::WoodPressurePlate(wood) => match wood {
        WoodType::Crimson | WoodType::Warped => Part::NetherWoodPlate,
        WoodType::Bamboo => Part::BambooPlate,
        WoodType::Cherry => Part::CherryPlate,
        _ => Part::WoodPlate,
      },
      BlockKind::StonePressurePlate
      | BlockKind::PolishedBlackstonePressurePlate => Part::StonePlate,
      BlockKind::LightWeightedPressurePlate
      | BlockKind::HeavyWeightedPressurePlate => Part::MetalPlate,
      BlockKind::TripwireHook => Part::TripwireHook,
      _ => return None,
    };
    Some(part)
  }

  /// The name of the event of this family in the owner's sound table: that
  /// of opening or coming on when `on` is true, and that of shutting or
  /// going off when it is false.
  pub fn event(self, on: bool) -> String {
    let (family, moves) = self.names();
    format!("block.{family}.{}", moves[usize::from(on)])
  }

  /// The volume that this family is played at, as the table lists it: the
  /// doors, the trapdoors, the gates, the buttons and the plates at 1.0,
  /// whose clips are quiet themselves where they should be, the lids at 0.5,
  /// a tripwire hook at 0.4 and a lever at 0.3.
  ///
  /// APPROX: the table lists no volume for a plain copper chest, which takes
  /// that of the other chests.
  pub fn volume(self) -> f32 {
    match self {
      MovingPart::Chest
      | MovingPart::CopperChest
      | MovingPart::WeatheredCopperChest
      | MovingPart::OxidizedCopperChest
      | MovingPart::Barrel
      | MovingPart::ShulkerBox => 0.5,
      MovingPart::TripwireHook => 0.4,
      MovingPart::Lever => 0.3,
      _ => 1.0,
    }
  }

  /// The name of this family in the event names of the table, and those of
  /// its two moves, shutting before opening.
  fn names(self) -> (&'static str, [&'static str; 2]) {
    match self {
      MovingPart::WoodDoor => ("wooden_door", SWINGS),
      MovingPart::NetherWoodDoor => ("nether_wood_door", SWINGS),
      MovingPart::BambooDoor => ("bamboo_wood_door", SWINGS),
      MovingPart::CherryDoor => ("cherry_wood_door", SWINGS),
      MovingPart::CopperDoor => ("copper_door", SWINGS),
      MovingPart::IronDoor => ("iron_door", SWINGS),
      MovingPart::WoodTrapdoor => ("wooden_trapdoor", SWINGS),
      MovingPart::NetherWoodTrapdoor => ("nether_wood_trapdoor", SWINGS),
      MovingPart::BambooTrapdoor => ("bamboo_wood_trapdoor", SWINGS),
      MovingPart::CherryTrapdoor => ("cherry_wood_trapdoor", SWINGS),
      MovingPart::CopperTrapdoor => ("copper_trapdoor", SWINGS),
      MovingPart::IronTrapdoor => ("iron_trapdoor", SWINGS),
      MovingPart::WoodGate => ("fence_gate", SWINGS),
      MovingPart::NetherWoodGate => ("nether_wood_fence_gate", SWINGS),
      MovingPart::BambooGate => ("bamboo_wood_fence_gate", SWINGS),
      MovingPart::CherryGate => ("cherry_wood_fence_gate", SWINGS),
      MovingPart::Chest => ("chest", SWINGS),
      MovingPart::CopperChest => ("copper_chest", SWINGS),
      MovingPart::WeatheredCopperChest => {
        ("copper_chest_weathered", SWINGS)
      }
      MovingPart::OxidizedCopperChest => ("copper_chest_oxidized", SWINGS),
      MovingPart::Barrel => ("barrel", SWINGS),
      MovingPart::ShulkerBox => ("shulker_box", SWINGS),
      MovingPart::Lever => ("lever", LEVER_CLICKS),
      MovingPart::WoodButton => ("wooden_button", CLICKS),
      MovingPart::NetherWoodButton => ("nether_wood_button", CLICKS),
      MovingPart::BambooButton => ("bamboo_wood_button", CLICKS),
      MovingPart::CherryButton => ("cherry_wood_button", CLICKS),
      MovingPart::StoneButton => ("stone_button", CLICKS),
      MovingPart::WoodPlate => ("wooden_pressure_plate", CLICKS),
      MovingPart::NetherWoodPlate => ("nether_wood_pressure_plate", CLICKS),
      MovingPart::BambooPlate => ("bamboo_wood_pressure_plate", CLICKS),
      MovingPart::CherryPlate => ("cherry_wood_pressure_plate", CLICKS),
      MovingPart::StonePlate => ("stone_pressure_plate", CLICKS),
      MovingPart::MetalPlate => ("metal_pressure_plate", CLICKS),
      MovingPart::TripwireHook => ("tripwire", CLICKS),
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r612_the_index_follows_the_all_order() {
    assert_eq!(MovingPart::ALL.len(), MovingPart::COUNT);
    for (position, part) in MovingPart::ALL.iter().enumerate() {
      assert_eq!(part.index(), position);
    }
  }

  #[test]
  fn r612_a_part_names_its_two_events() {
    let wood = MovingPart::WoodDoor;
    assert_eq!(wood.event(true), "block.wooden_door.open");
    assert_eq!(wood.event(false), "block.wooden_door.close");
    let plate = MovingPart::MetalPlate;
    assert_eq!(plate.event(true), "block.metal_pressure_plate.click_on");
    assert_eq!(plate.event(false), "block.metal_pressure_plate.click_off");
    let hook = MovingPart::TripwireHook;
    assert_eq!(hook.event(true), "block.tripwire.click_on");
    // The table has one event for both ways of a lever.
    assert_eq!(MovingPart::Lever.event(true), "block.lever.click");
    assert_eq!(MovingPart::Lever.event(false), "block.lever.click");
  }

  #[test]
  fn r612_what_opens_or_clicks_has_a_part_and_nothing_else_has() {
    // Every kind that the world moves by a hand or by power has one, and
    // every kind that the session opens as a chest does.
    let mut found: Vec<MovingPart> = Vec::new();
    for kind in BlockKind::all() {
      let moves = kind.is_door()
        || kind.is_trapdoor()
        || kind.is_switch()
        || kind.is_pressure_plate()
        || kind.is_chest()
        || kind.is_shulker_box()
        || matches!(
          kind,
          BlockKind::Barrel
            | BlockKind::ProvisionChest
            | BlockKind::TripwireHook
            | BlockKind::FenceGate(_)
        );
      let part = MovingPart::of_kind(kind);
      assert_eq!(part.is_some(), moves, "{kind:?}");
      found.extend(part);
    }
    for part in MovingPart::ALL {
      assert!(found.contains(&part), "no block is a {part:?}");
    }
  }

  #[test]
  fn r612_a_block_sounds_as_its_material_does() {
    let of = |kind| MovingPart::of_kind(kind).expect("it opens or clicks");
    let oak = BlockKind::WoodDoor(WoodType::Oak);
    assert_eq!(of(oak), MovingPart::WoodDoor);
    let warped = BlockKind::WoodTrapdoor(WoodType::Warped);
    assert_eq!(of(warped), MovingPart::NetherWoodTrapdoor);
    let crimson = BlockKind::FenceGate(WoodType::Crimson);
    assert_eq!(of(crimson), MovingPart::NetherWoodGate);
    assert_eq!(MovingPart::WoodGate.event(true), "block.fence_gate.open");
    let bamboo = BlockKind::WoodButton(WoodType::Bamboo);
    assert_eq!(of(bamboo), MovingPart::BambooButton);
    let cherry = BlockKind::WoodPressurePlate(WoodType::Cherry);
    assert_eq!(of(cherry), MovingPart::CherryPlate);
    // Neither the weather nor the wax changes the sound of a copper door,
    // and the weather changes that of a copper chest.
    for stage in CopperStage::ALL {
      let bare = BlockKind::CopperDoor(stage);
      let waxed = BlockKind::WaxedCopperDoor(stage);
      assert_eq!(of(bare), MovingPart::CopperDoor);
      assert_eq!(of(waxed), MovingPart::CopperDoor);
    }
    let chests = CopperStage::ALL.map(|s| of(BlockKind::CopperChest(s)));
    let wanted = [
      MovingPart::CopperChest,
      MovingPart::CopperChest,
      MovingPart::WeatheredCopperChest,
      MovingPart::OxidizedCopperChest,
    ];
    assert_eq!(chests, wanted);
  }
}
