//! The boats with a chest as items (Spec 8.10.4, 7.2.3, 7.4.2; R568):
//! their rows, their recipe of a chest and a boat in any layout, and
//! their burn time.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{BlockKind, Content, ItemKind, ItemUse, WoodType};
use haiku_items::{CraftingGrid, ItemStack};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The layouts tried for the recipe, as the side of the grid and the
/// cells of the chest and of the boat: side by side in the inventory's
/// grid, and apart in the Crafting Table's.
const LAYOUTS: [(u8, usize, usize); 3] = [(2, 0, 1), (2, 3, 0), (3, 8, 3)];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// What a grid of side `width` crafts from `chest` in the cell `a` and
/// `boat` in the cell `b`, as kind and count.
fn crafted(
  width: u8,
  (a, chest): (usize, ItemKind),
  (b, boat): (usize, ItemKind),
) -> Option<(ItemKind, u8)> {
  let c = Content::get();
  let mut grid = CraftingGrid::new(width);
  *grid.cell_mut(a) = Some(ItemStack::of(chest, 1, c));
  *grid.cell_mut(b) = Some(ItemStack::of(boat, 1, c));
  let made = grid.find_match(c)?;
  Some((made.result.def(c).kind, made.result.count))
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[test]
fn r568_a_chest_and_a_boat_make_the_boat_with_a_chest_of_its_wood() {
  let chest = ItemKind::Block(BlockKind::Chest);
  for wood in WoodType::WITH_BOAT {
    let boat = ItemKind::Boat(wood);
    for (width, a, b) in LAYOUTS {
      let made = crafted(width, (a, chest), (b, boat));
      let want = Some((ItemKind::ChestBoat(wood), 1));
      assert_eq!(made, want, "{wood:?} in a grid of {width} (L2834)");
    }
  }
  // Two boats, or a boat with a chest and one more chest, make nothing.
  let oak = ItemKind::Boat(WoodType::Oak);
  assert_eq!(crafted(3, (0, oak), (1, oak)), None);
  let full = ItemKind::ChestBoat(WoodType::Oak);
  assert_eq!(crafted(3, (0, chest), (1, full)), None);
}

#[test]
fn r568_each_boat_with_a_chest_stacks_to_one_and_burns_1200_ticks() {
  let c = Content::get();
  for wood in WoodType::WITH_BOAT {
    let def = c.items.def(c.items.id(ItemKind::ChestBoat(wood)));
    assert_eq!(def.max_stack, 1, "{wood:?} (L2367)");
    assert_eq!(def.fuel_ticks, 1200, "{wood:?} (L2912)");
    assert_eq!(def.use_kind, ItemUse::PlaceChestBoat(wood));
  }
  let row = |wood: WoodType| {
    let def = c.items.def(c.items.id(ItemKind::ChestBoat(wood)));
    (def.name, def.display_name)
  };
  let named = ("dark_oak_chest_boat", "Dark Oak Chest Boat");
  assert_eq!(row(WoodType::DarkOak), named);
  // The raft is named as the item picture of the packs is.
  let named = ("bamboo_chest_raft", "Bamboo Chest Raft");
  assert_eq!(row(WoodType::Bamboo), named);
}
