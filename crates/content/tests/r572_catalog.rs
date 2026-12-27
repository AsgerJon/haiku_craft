//! The catalog figures that R572 corrected against the spec: six fuels,
//! three flammability pairs, two blast resistances, the cat's fall and the
//! fox's food.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{
  BlockDef, BlockKind, Content, Flammability, FoodKind, ItemKind, MobKind,
};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The registered definition of the block `kind`.
fn def_of(kind: BlockKind) -> &'static BlockDef {
  let blocks = &Content::get().blocks;
  blocks.def(blocks.id(kind))
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[test]
fn r572_the_six_stations_of_l2915_burn_300_ticks() {
  let items = &Content::get().items;
  for kind in [
    BlockKind::Jukebox,
    BlockKind::NoteBlock,
    BlockKind::Loom,
    BlockKind::CartographyTable,
    BlockKind::FletchingTable,
    BlockKind::SmithingTable,
  ] {
    let def = items.def(items.id(ItemKind::Block(kind)));
    assert_eq!(def.fuel_ticks, 300, "{kind:?} (L2915)");
  }
}

#[test]
fn r572_dried_kelp_and_the_azaleas_burn_as_leaves_do() {
  let want = Flammability {
    ignite: 30,
    burn: 60,
  };
  for kind in [
    BlockKind::DriedKelpBlock,
    BlockKind::Azalea,
    BlockKind::FloweringAzalea,
  ] {
    let got = def_of(kind).flammability;
    assert_eq!(got, Some(want), "{kind:?} (L1487, L2040)");
  }
}

#[test]
fn r572_the_jukebox_and_the_nether_portal_resist_as_the_spec_says() {
  let jukebox = def_of(BlockKind::Jukebox);
  let got = (jukebox.hardness, jukebox.resistance);
  assert_eq!(got, (2.0, 6.0), "L1741");
  let portal = def_of(BlockKind::NetherPortal);
  let got = (portal.hardness, portal.resistance);
  assert_eq!(got, (-1.0, -1.0), "L1763");
}

#[test]
fn r572_the_cat_and_the_chicken_take_no_fall_damage() {
  let c = Content::get();
  for kind in [MobKind::Cat, MobKind::Chicken] {
    assert!(c.mob(kind).fall_immune, "{kind:?} (L1939, L4583)");
  }
  assert!(!c.mob(MobKind::Wolf).fall_immune, "L4583 names no wolf");
}

#[test]
fn r572_the_fox_breeds_on_both_berries() {
  let foods = Content::get().mob(MobKind::Fox).breed_foods;
  for berry in [FoodKind::SweetBerries, FoodKind::GlowBerries] {
    assert!(foods.contains(&ItemKind::Food(berry)), "{berry:?} (L3627)");
  }
}
