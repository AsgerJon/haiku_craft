//! NavTraits: what a block is to a creature that looks for a way (R577).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{
  BlockKind, FluidKind, Profession, SmallFlower, StateFlags, StateInfo,
};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A bit set of the facts about a block that the rules for a step and for a
/// place to stand ask for (villager document, 16.3 and 16.4; R577).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct NavTraits(u32);

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl NavTraits {
  /// None at all.
  pub(crate) const NONE: NavTraits = NavTraits(0);
  /// It hurts whoever enters or touches it. Lava is one of them.
  const HAZARD: NavTraits = NavTraits(1);
  /// Lava, also in part of the cell.
  pub(crate) const LAVA: NavTraits = NavTraits(1 << 1);
  /// Water, that of a waterlogged block included.
  pub(crate) const WATER: NavTraits = NavTraits(1 << 2);
  /// It leads to another world.
  const PORTAL: NavTraits = NavTraits(1 << 3);
  /// Open at the top with walls around it. Its middle looks like a floor
  /// one cell deep, and a body that steps in is caught.
  pub(crate) const HOLLOW: NavTraits = NavTraits(1 << 4);
  /// A cobweb, in which a body hardly moves.
  pub(crate) const COBWEB: NavTraits = NavTraits(1 << 5);
  /// Farmland, which a jump or a fall tramples.
  pub(crate) const FARMLAND: NavTraits = NavTraits(1 << 6);
  /// A ladder.
  pub(crate) const LADDER: NavTraits = NavTraits(1 << 7);
  /// Scaffolding.
  const SCAFFOLD: NavTraits = NavTraits(1 << 8);
  /// Any door.
  pub(crate) const DOOR: NavTraits = NavTraits(1 << 9);
  /// A wooden or copper door, which a villager opens (4.2).
  pub(crate) const HAND_DOOR: NavTraits = NavTraits(1 << 10);
  /// A stair.
  const STAIRS: NavTraits = NavTraits(1 << 11);
  /// A rail of any kind.
  const RAIL: NavTraits = NavTraits(1 << 12);
  /// A half of a bed.
  const BED: NavTraits = NavTraits(1 << 13);
  /// Something in a house that nobody stands on.
  const FURNITURE: NavTraits = NavTraits(1 << 14);
  /// A body in the cell climbs, as on a ladder and on vines, so that a jump
  /// rises no faster than that.
  pub(crate) const CLIMBABLE: NavTraits = NavTraits(1 << 15);

  /// What nothing on foot enters or stands on.
  pub(crate) const SHUNNED: NavTraits = NavTraits::HAZARD
    .union(NavTraits::PORTAL)
    .union(NavTraits::HOLLOW);

  /// What makes the cell in which it is a cell to pass through (16.3,
  /// "No-stop cells").
  pub(crate) const PASSAGE: NavTraits = NavTraits::DOOR
    .union(NavTraits::LADDER)
    .union(NavTraits::SCAFFOLD)
    .union(NavTraits::RAIL)
    .union(NavTraits::COBWEB);

  /// What makes the place on top of it one to pass over (16.3, "No-stop
  /// cells").
  pub(crate) const PERCH: NavTraits = NavTraits::STAIRS
    .union(NavTraits::BED)
    .union(NavTraits::FURNITURE)
    .union(NavTraits::SCAFFOLD);

  /// Those of a block of `kind`, which is `lit` if it can be, whose state
  /// has the facts `info`.
  pub(crate) fn of(
    kind: BlockKind,
    lit: bool,
    info: &StateInfo,
  ) -> NavTraits {
    let fluid = info.fluid.map(|fluid| fluid.kind);
    let climbs = info.flags.contains(StateFlags::CLIMBABLE);
    let lava = NavTraits::LAVA.union(NavTraits::HAZARD);
    let facts = [
      (is_harmful(kind, lit), NavTraits::HAZARD),
      (fluid == Some(FluidKind::Lava), lava),
      (fluid == Some(FluidKind::Water), NavTraits::WATER),
      (is_portal(kind), NavTraits::PORTAL),
      (is_hollow(kind), NavTraits::HOLLOW),
      (kind == BlockKind::Cobweb, NavTraits::COBWEB),
      (kind == BlockKind::Farmland, NavTraits::FARMLAND),
      (kind == BlockKind::Ladder, NavTraits::LADDER),
      (kind == BlockKind::Scaffolding, NavTraits::SCAFFOLD),
      (kind.is_door(), NavTraits::DOOR),
      (kind.is_hand_door(), NavTraits::HAND_DOOR),
      (is_stair(kind), NavTraits::STAIRS),
      (kind.is_rail(), NavTraits::RAIL),
      (matches!(kind, BlockKind::Bed(_)), NavTraits::BED),
      (is_furniture(kind), NavTraits::FURNITURE),
      (climbs, NavTraits::CLIMBABLE),
    ];
    facts
      .into_iter()
      .filter(|&(holds, _)| holds)
      .fold(NavTraits::NONE, |all, (_, one)| all.union(one))
  }

  /// Whether any of the traits `o` is among these.
  pub(crate) const fn intersects(self, o: NavTraits) -> bool {
    self.0 & o.0 != 0
  }

  /// The traits of both.
  const fn union(self, o: NavTraits) -> NavTraits {
    NavTraits(self.0 | o.0)
  }
}

/// Whether a villager keeps out of the cell of `kind`, which is `lit`,
/// since it hurts (16.3). Lava is known by its fluid.
///
/// APPROX: this list holds with the switch "Smarter villagers" off too. The
/// document leaves the game's own way finding out.
fn is_harmful(kind: BlockKind, lit: bool) -> bool {
  match kind {
    BlockKind::Campfire | BlockKind::SoulCampfire => lit,
    _ => matches!(
      kind,
      BlockKind::Fire
        | BlockKind::MagmaBlock
        | BlockKind::Cactus
        | BlockKind::SweetBerryBush
        | BlockKind::PowderSnow
        | BlockKind::Flower(SmallFlower::WitherRose)
    ),
  }
}

/// Whether `kind` is the pane of a portal (16.3), with the switch on and off
/// alike (APPROX).
fn is_portal(kind: BlockKind) -> bool {
  matches!(kind, BlockKind::NetherPortal | BlockKind::EndPortal)
}

/// Whether `kind` is open at the top with walls around it.
fn is_hollow(kind: BlockKind) -> bool {
  matches!(
    kind,
    BlockKind::Composter | BlockKind::Cauldron | BlockKind::Hopper
  )
}

/// Whether `kind` is a stair of any material.
fn is_stair(kind: BlockKind) -> bool {
  matches!(
    kind,
    BlockKind::RockStairs(_)
      | BlockKind::WoodStairs(_)
      | BlockKind::BambooMosaicStairs
      | BlockKind::WoolStairs(_)
      | BlockKind::ConcreteStairs(_)
      | BlockKind::CutCopperStairs(_)
      | BlockKind::WardedStoneBrickStairs
      | BlockKind::WardedDeepslateBrickStairs
  )
}

/// Whether `kind` counts as furniture, on which no villager stands still
/// (16.3). A bed has a trait of its own.
///
/// APPROX: the document gives no list. This is every job site, and what a
/// house holds beside them.
fn is_furniture(kind: BlockKind) -> bool {
  Profession::for_job_site(kind).is_some()
    || kind.is_chest()
    || matches!(
      kind,
      BlockKind::CraftingTable
        | BlockKind::Furnace
        | BlockKind::EnchantingTable
        | BlockKind::Anvil
        | BlockKind::ChippedAnvil
        | BlockKind::DamagedAnvil
        | BlockKind::Bell
        | BlockKind::FlowerPot
        | BlockKind::Potted(_)
        | BlockKind::Cake
        | BlockKind::CandleCake
        | BlockKind::DyedCandleCake(_)
        | BlockKind::DecoratedPot
        | BlockKind::Campfire
        | BlockKind::SoulCampfire
    )
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use haiku_content::{Content, DyeColor, RockKind, WoodType};

  /// The traits of the default state of `kind`, which is `lit` or not.
  fn lit(kind: BlockKind, lit: bool) -> NavTraits {
    let blocks = &Content::get().blocks;
    let info = blocks.info(blocks.default_state(kind));
    NavTraits::of(kind, lit, info)
  }

  /// The traits of the default state of `kind`, not lit.
  fn of(kind: BlockKind) -> NavTraits {
    lit(kind, false)
  }

  #[test]
  fn r577_every_family_of_stairs_is_known_by_its_name() {
    // A family that is added later must not be missed here.
    let blocks = &Content::get().blocks;
    let mut seen = 0;
    for index in 0..blocks.state_count() {
      let id = u16::try_from(index).expect("the states fit a u16");
      let kind = blocks.kind_of(haiku_content::BlockStateId(id));
      let named = format!("{kind:?}").contains("Stairs");
      assert_eq!(is_stair(kind), named, "{kind:?}");
      seen += u32::from(named);
    }
    assert!(seen > 0);
  }

  #[test]
  fn r577_the_traits_follow_the_lists_of_the_document() {
    // Villager document 16.3 and 16.4.
    let oak = WoodType::Oak;
    let red = DyeColor::Red;
    let shunned = [BlockKind::Lava, BlockKind::Fire, BlockKind::EndPortal];
    let passed = [
      BlockKind::WoodDoor(oak),
      BlockKind::IronDoor,
      BlockKind::Ladder,
      BlockKind::Scaffolding,
      BlockKind::PoweredRail,
      BlockKind::Cobweb,
    ];
    let perches = [
      BlockKind::WoodStairs(oak),
      BlockKind::Bed(red),
      BlockKind::Lectern,
      BlockKind::Chest,
      BlockKind::FlowerPot,
      BlockKind::Scaffolding,
    ];
    let none = [
      BlockKind::Air,
      BlockKind::Rock(RockKind::Stone),
      BlockKind::Carpet(red),
      BlockKind::Torch,
    ];
    let groups = [
      (NavTraits::SHUNNED, &shunned[..]),
      (NavTraits::PASSAGE, &passed[..]),
      (NavTraits::PERCH, &perches[..]),
    ];
    for (traits, kinds) in groups {
      for &kind in kinds {
        assert!(of(kind).intersects(traits), "{kind:?}");
      }
    }
    for kind in none {
      assert_eq!(of(kind), NavTraits::NONE, "{kind:?}");
    }
    assert!(of(BlockKind::Lava).intersects(NavTraits::LAVA));
    assert!(of(BlockKind::Farmland).intersects(NavTraits::FARMLAND));
    assert!(!of(BlockKind::IronDoor).intersects(NavTraits::HAND_DOOR));
    for kind in [BlockKind::Ladder, BlockKind::Vine] {
      assert!(of(kind).intersects(NavTraits::CLIMBABLE), "{kind:?}");
    }
    assert!(!of(BlockKind::Vine).intersects(NavTraits::PASSAGE));
    // A campfire is a hazard while it burns, and furniture when it is out.
    let fire = lit(BlockKind::Campfire, true);
    let ash = of(BlockKind::Campfire);
    assert!(fire.intersects(NavTraits::SHUNNED));
    assert!(!ash.intersects(NavTraits::SHUNNED));
    assert!(ash.intersects(NavTraits::PERCH));
  }
}
