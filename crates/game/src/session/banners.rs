//! The layers of a banner that falls without a player: from its wall or its
//! ground, before a piston, or in a blast (L1475, L1710; R652).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::Content;
use haiku_core::BlockPos;
use haiku_items::{
  drops_with_contents, BlockEntities, BlockEntity, ItemStack,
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

/// The `stacks` that the block at `pos` dropped, with the layers of the
/// banner that stood there on the banner among them.
///
/// The world tells of the drop before it tells that the entity is lost, so
/// the entity still lies in its place. It is taken out here, and the later
/// event finds none. Where no banner of its colour is among the stacks, as
/// for a drop of another block, everything stays as it is.
pub(super) fn banner_drops(
  entities: &mut BlockEntities,
  pos: BlockPos,
  stacks: Vec<ItemStack>,
  c: &Content,
) -> Vec<ItemStack> {
  let Some(BlockEntity::Banner(arms)) = entities.get(pos) else {
    return stacks;
  };
  let field = Some(arms.field);
  if !stacks.iter().any(|stack| stack.banner_field(c) == field) {
    return stacks;
  }
  let entity = entities.remove(pos).expect("the entry was just read");
  drops_with_contents(stacks, entity, c)
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use haiku_content::{
    BannerArms, BannerLayer, BannerPattern, BlockKind, DyeColor, ItemKind,
  };

  /// The cell of the banner of the tests.
  const AT: BlockPos = BlockPos::new(5, 64, 9);

  /// A red field with a white cross.
  fn cross() -> BannerArms {
    BannerArms::plain(DyeColor::Red).with_layer(BannerLayer {
      pattern: BannerPattern::Cross,
      dye: DyeColor::White,
    })
  }

  /// One plain banner of `dye`.
  fn banner(dye: DyeColor) -> ItemStack {
    let kind = ItemKind::Block(BlockKind::Banner(dye));
    ItemStack::of(kind, 1, Content::get())
  }

  /// A store with the banner of `cross` at `AT`.
  fn store() -> BlockEntities {
    let mut entities = BlockEntities::new();
    entities.insert(AT, BlockEntity::Banner(cross()));
    entities
  }

  #[test]
  fn r652_a_banner_that_falls_keeps_its_layers() {
    let c = Content::get();
    let mut entities = store();
    let red = vec![banner(DyeColor::Red)];
    let out = banner_drops(&mut entities, AT, red.clone(), c);
    assert_eq!(out.len(), 1);
    assert_eq!(out[0].arms, Some(cross()), "L1710");
    assert!(entities.get(AT).is_none(), "the entry is used up");
    // The next one that falls from the place is plain.
    assert_eq!(banner_drops(&mut entities, AT, red.clone(), c), red);
  }

  #[test]
  fn r652_another_drop_leaves_the_banner_its_layers() {
    let c = Content::get();
    let mut entities = store();
    let blue = vec![banner(DyeColor::Blue)];
    assert_eq!(banner_drops(&mut entities, AT, blue.clone(), c), blue);
    let red = vec![banner(DyeColor::Red)];
    let beside = AT.offset(haiku_core::Direction::Up);
    assert_eq!(banner_drops(&mut entities, beside, red.clone(), c), red);
    assert!(entities.get(AT).is_some());
  }
}
