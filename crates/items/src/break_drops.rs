//! Break drops: the stacks a broken block leaves, with the contents of
//! its block entity (Spec 4.4.12; R247).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::Content;

use crate::{BlockEntity, ItemStack};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The drops of a broken block, with the contents of its block entity.
///
/// A chest entity is a shulker box's slots (R247). They ride on the
/// first shulker box drop that holds no contents yet, when the slots
/// hold a stack (Spec 4.4.12, L1712, L1741). Otherwise they spill
/// after the drops, as a chest's do (Spec 4.4.12, L1743, inferred).
/// A furnace spills its input, fuel, and output in that order.
pub fn drops_with_contents(
  mut drops: Vec<ItemStack>,
  entity: BlockEntity,
  c: &Content,
) -> Vec<ItemStack> {
  match entity {
    BlockEntity::Chest(chest) => {
      let slots = chest.into_slots();
      let holds_any = slots.iter().any(Option::is_some);
      match drops.iter().position(|d| is_empty_shulker(d, c)) {
        Some(i) if holds_any => {
          drops[i] = drops[i].clone().with_contents(slots, c);
          drops
        }
        _ => {
          drops.extend(slots.into_iter().flatten());
          drops
        }
      }
    }
    BlockEntity::Furnace(furnace) => {
      drops.extend(
        [furnace.input, furnace.fuel, furnace.output]
          .into_iter()
          .flatten(),
      );
      drops
    }
    // R307: a dispenser, dropper, or crafter spills its grid in slot order,
    // as a chest does (Spec 4.4.12); no shulker box rides on it.
    BlockEntity::Dispenser(grid)
    | BlockEntity::Dropper(grid)
    | BlockEntity::Crafter(grid) => {
      drops.extend(grid.into_slots().into_iter().flatten());
      drops
    }
    // R308: a hopper spills its five slots in order, as a chest does
    // (Spec 4.4.12, L1743, inferred); no shulker box rides on it.
    BlockEntity::Hopper(hopper) => {
      drops.extend(hopper.into_store().into_slots().into_iter().flatten());
      drops
    }
    // R402: a brewing stand spills its bottles, then its ingredient and
    // fuel (APPROX: the order is ours, as a furnace's is).
    BlockEntity::BrewingStand(stand) => {
      let stand = *stand;
      drops.extend(stand.bottles.into_iter().flatten());
      drops.extend(stand.ingredient);
      drops.extend(stand.fuel);
      drops
    }
    // R424: a sign's text goes with the sign, which drops its own item
    // through the block's loot rule, so the entity adds no stacks.
    BlockEntity::Sign(_) => drops,
    // R533: a pedestal spills the item it holds after the block's own
    // drop. A running ritual ends with the keystone, with nothing made.
    BlockEntity::Pedestal(pedestal) => {
      drops.extend(pedestal.into_item());
      drops
    }
    // R540: a spawner holds no stacks, and its block drops nothing.
    BlockEntity::Spawner(_) => drops,
    // R601: a loom spills its fruit, that of the pair in progress
    // included, and its wings.
    BlockEntity::WingLoom(loom) => {
      drops.extend(loom.into_stacks(c));
      drops
    }
    // R601: a lectern spills the ship's book, but nothing that is fixed.
    BlockEntity::Lectern(lectern) => {
      drops.extend(lectern.into_stack(c));
      drops
    }
    // R652: the layers of a banner ride on the banner that drops (L1710).
    // Where none of its colour does, they are lost with the block.
    BlockEntity::Banner(arms) => {
      let bare = |d: &ItemStack| {
        d.arms.is_none() && d.banner_field(c) == Some(arms.field)
      };
      if let Some(i) = drops.iter().position(bare) {
        drops[i] = drops[i].clone().with_arms(arms, c);
      }
      drops
    }
  }
}

/// Whether `stack` is a shulker box that holds no contents yet.
fn is_empty_shulker(stack: &ItemStack, c: &Content) -> bool {
  stack.contents.is_none() && stack.is_shulker_box(c)
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::{BookId, Container, Furnace, Hopper, Lectern, WingLoom};
  use haiku_content::{BlockKind, CookingStation, ItemKind};

  fn content() -> &'static Content {
    Content::get()
  }

  fn shulker(c: &Content) -> ItemStack {
    ItemStack::of(ItemKind::Block(BlockKind::ShulkerBox), 1, c)
  }

  fn chest_with_bones(c: &Content) -> Container {
    let mut chest = Container::new(27);
    *chest.slot_mut(4) = Some(ItemStack::of(ItemKind::Bone, 3, c));
    chest
  }

  #[test]
  fn r247_a_shulker_drop_takes_the_chest_slots() {
    let c = content();
    let entity = BlockEntity::Chest(chest_with_bones(c));
    let out = drops_with_contents(vec![shulker(c)], entity, c);
    assert_eq!(out.len(), 1, "the box is the only stack");
    let slots = out[0].contents.as_ref().expect("the box keeps its slots");
    assert_eq!(slots.len(), 27);
    assert_eq!(slots[4], Some(ItemStack::of(ItemKind::Bone, 3, c)));
  }

  #[test]
  fn r247_a_chest_spills_its_stacks_after_the_drops() {
    let c = content();
    let chest = ItemStack::of(ItemKind::Block(BlockKind::Chest), 1, c);
    let entity = BlockEntity::Chest(chest_with_bones(c));
    let out = drops_with_contents(vec![chest.clone()], entity, c);
    let bones = ItemStack::of(ItemKind::Bone, 3, c);
    assert_eq!(out, vec![chest, bones]);
  }

  #[test]
  fn r247_a_shulker_entity_with_no_shulker_drop_spills() {
    let c = content();
    let chest = ItemStack::of(ItemKind::Block(BlockKind::Chest), 1, c);
    let entity = BlockEntity::Chest(chest_with_bones(c));
    let out = drops_with_contents(vec![chest.clone()], entity, c);
    assert_eq!(out.len(), 2);
    assert_eq!(out[0], chest);
    assert_eq!(out[1], ItemStack::of(ItemKind::Bone, 3, c));
    assert!(out.iter().all(|s| s.contents.is_none()));
  }

  #[test]
  fn r652_the_layers_ride_on_the_banner_that_drops() {
    use haiku_content::{
      BannerArms, BannerLayer, BannerPattern, DyeColor,
    };
    let c = content();
    let of = |dye: DyeColor| {
      ItemStack::of(ItemKind::Block(BlockKind::Banner(dye)), 1, c)
    };
    let arms = BannerArms::plain(DyeColor::Red).with_layer(BannerLayer {
      pattern: BannerPattern::Cross,
      dye: DyeColor::Black,
    });
    let entity = BlockEntity::Banner(arms);
    let red = drops_with_contents(
      vec![of(DyeColor::Blue), of(DyeColor::Red)],
      entity.clone(),
      c,
    );
    assert_eq!(red.len(), 2, "L1710");
    assert_eq!((red[0].arms, red[1].arms), (None, Some(arms)));
    let blue = drops_with_contents(vec![of(DyeColor::Blue)], entity, c);
    assert_eq!(blue, vec![of(DyeColor::Blue)], "no arms of another field");
  }

  #[test]
  fn r247_an_empty_shulker_keeps_no_contents() {
    let c = content();
    let entity = BlockEntity::Chest(Container::new(27));
    let out = drops_with_contents(vec![shulker(c)], entity, c);
    assert_eq!(out, vec![shulker(c)]);
    assert!(out[0].contents.is_none());
  }

  #[test]
  fn r247_a_furnace_spills_input_fuel_then_output() {
    let c = content();
    let mut furnace = Furnace::new(CookingStation::Furnace);
    furnace.input = Some(ItemStack::of(ItemKind::Bone, 1, c));
    furnace.fuel = Some(ItemStack::of(ItemKind::Charcoal, 2, c));
    furnace.output = Some(ItemStack::of(ItemKind::Flint, 4, c));
    let entity = BlockEntity::Furnace(Box::new(furnace));
    let out = drops_with_contents(Vec::new(), entity, c);
    assert_eq!(
      out,
      vec![
        ItemStack::of(ItemKind::Bone, 1, c),
        ItemStack::of(ItemKind::Charcoal, 2, c),
        ItemStack::of(ItemKind::Flint, 4, c),
      ]
    );
  }

  #[test]
  fn r307_a_dispenser_dropper_or_crafter_spills_its_grid_in_order() {
    let c = content();
    let mut grid = Container::new(9);
    *grid.slot_mut(0) = Some(ItemStack::of(ItemKind::Bone, 2, c));
    *grid.slot_mut(7) = Some(ItemStack::of(ItemKind::Flint, 1, c));
    let expected = vec![
      ItemStack::of(ItemKind::Bone, 2, c),
      ItemStack::of(ItemKind::Flint, 1, c),
    ];
    for entity in [
      BlockEntity::Dispenser(grid.clone()),
      BlockEntity::Dropper(grid.clone()),
      BlockEntity::Crafter(grid.clone()),
    ] {
      let out = drops_with_contents(Vec::new(), entity, c);
      assert_eq!(out, expected);
    }
  }

  #[test]
  fn r601_a_loom_at_work_and_a_lectern_spill_what_they_hold() {
    let c = content();
    let fruit = ItemKind::Food(haiku_content::FoodKind::ChorusFruit);
    let loom = WingLoom {
      fruit: Some(ItemStack::of(fruit, 8, c)),
      wings: None,
      work_left: 5,
    };
    let entity = BlockEntity::WingLoom(Box::new(loom));
    let out = drops_with_contents(Vec::new(), entity, c);
    let expected =
      vec![ItemStack::of(fruit, 8, c), ItemStack::of(fruit, 32, c)];
    assert_eq!(out, expected);
    let stand = ItemStack::of(ItemKind::Block(BlockKind::Lectern), 1, c);
    let mut lectern = Lectern {
      book: Some(BookId::ToSteerHer),
      fixed: false,
    };
    let out = drops_with_contents(
      vec![stand.clone()],
      BlockEntity::Lectern(lectern),
      c,
    );
    let book = ItemStack::of(ItemKind::ShipBook, 1, c);
    assert_eq!(out, vec![stand, book]);
    lectern.fixed = true;
    let entity = BlockEntity::Lectern(lectern);
    assert!(drops_with_contents(Vec::new(), entity, c).is_empty());
  }

  #[test]
  fn r308_a_hopper_spills_its_five_slots_in_order() {
    let c = content();
    let mut hopper = Hopper::new();
    *hopper.store_mut().slot_mut(1) =
      Some(ItemStack::of(ItemKind::Bone, 3, c));
    *hopper.store_mut().slot_mut(4) =
      Some(ItemStack::of(ItemKind::Flint, 2, c));
    let out =
      drops_with_contents(Vec::new(), BlockEntity::Hopper(hopper), c);
    let expected = vec![
      ItemStack::of(ItemKind::Bone, 3, c),
      ItemStack::of(ItemKind::Flint, 2, c),
    ];
    assert_eq!(out, expected);
  }
}
