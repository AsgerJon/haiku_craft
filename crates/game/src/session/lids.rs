//! What keeps a lid shut and is no block: a boat in the half block that the
//! lid of a shulker box moves into (the owner, 28 December 2026, issue 6;
//! R682). What a block does is the world's (`World::container_is_held_shut`)
//! and is asked at the use itself.
//!
//! Gaps, both named by the owner: a shulker keeps a lid shut too, and there
//! is no shulker among the creatures yet; and a cat that sits on a chest
//! keeps it shut, and no cat of this game sits down: a tame one follows or
//! stands. Neither rule has anything to look at, so neither is here.
//!
//! APPROX: the owner says when a box stays shut and not what happens when
//! something comes into the way of a lid that is open. Nothing does: the
//! screen stays, the lid stays up and shuts with the screen, and the next
//! use finds the way barred. A lid pushes nobody out of its way either, who
//! stands on the box or beside it.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_items::MenuKind;

use super::Session;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Session {
  /// Takes back the screen of a shulker box that a use has just opened when
  /// a boat lies in the way of its lid (R682). The use is spent all the
  /// same. The tick calls it right after the player, before anything shows
  /// the screen or plays the lid.
  pub(super) fn hold_lid_shut(&mut self) {
    let Some(menu) = &self.player.menu else {
      return;
    };
    if menu.kind != MenuKind::ShulkerBox {
      return;
    }
    let at = menu.targets[0];
    let space = self.world.shulker_lid_space(at);
    if space.is_some_and(|space| self.entities.stops_a_lid(space)) {
      self.player.menu = None;
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::super::menu_tests::{
    dropped, put, scratch, session_in, stack, AT,
  };
  use super::*;
  use crate::triggered::dispense;
  use haiku_content::{
    BlockKind, BlockStateId, Content, DyeColor, ItemKind, MobKind,
    PropertyKey, RockKind, WoodType,
  };
  use haiku_core::{Aabb, Direction, Vec3};
  use haiku_items::{BlockEntity, Container, ItemStack};
  use haiku_mobs::SpawnReason;
  use haiku_player::PlayerInput;
  use haiku_world::SetBlockFlags;

  /// The state of a shulker box that opens toward `way`.
  fn box_toward(way: Direction) -> BlockStateId {
    let blocks = &Content::get().blocks;
    let state = blocks.default_state(BlockKind::ShulkerBox);
    blocks.with_value(state, PropertyKey::Facing, way.index() as u8)
  }

  /// A session with a shulker box at `AT` that opens toward `way`.
  fn before_a_box(tag: &str, way: Direction) -> Session {
    let mut session = session_in(&scratch(tag));
    session
      .world
      .set_block(AT, box_toward(way), SetBlockFlags::DEFAULT)
      .expect("the cell lies in a loaded chunk");
    session
  }

  /// One tick of the player, who stands two blocks to the north of the box
  /// and looks at its near side, with a press of the use button, and whether
  /// the box is open after it. Its screen is closed again.
  fn press_opens(session: &mut Session) -> bool {
    let press = PlayerInput {
      use_item: true,
      use_held: true,
      ..PlayerInput::default()
    };
    // Nothing holds him in the empty world, so he starts from rest again.
    session.player.body.pos = Vec3::new(4.5, 63.0, 2.0);
    session.player.body.velocity = Vec3::ZERO;
    session.tick_player(&press, &[]);
    let kind = session.player.menu.take().map(|menu| menu.kind);
    assert!(matches!(kind, None | Some(MenuKind::ShulkerBox)));
    kind.is_some()
  }

  #[test]
  fn r682_a_boat_in_the_way_of_the_lid_keeps_a_shulker_box_shut() {
    let mut session = before_a_box("r682_boat", Direction::Up);
    assert!(press_opens(&mut session), "nothing is in its way");
    // The boat lies on the box, and so in the half block over it.
    let on_top = Vec3::new(4.5, 65.0, 4.5);
    let boat = session.entities.set_boat(WoodType::Oak, on_top, 0.0);
    assert!(!press_opens(&mut session), "the boat holds the lid");
    assert!(session.player.use_spent, "and the use is spent");
    session.entities.remove(boat);
    assert!(press_opens(&mut session), "the boat is gone");
    // One that floats a little higher leaves the lid its half block.
    let above = Vec3::new(4.5, 65.6, 4.5);
    session.entities.set_boat(WoodType::Oak, above, 0.0);
    assert!(press_opens(&mut session), "the lid goes under it");
  }

  #[test]
  fn r682_a_boat_counts_where_the_lid_goes_and_not_above_the_box() {
    let mut session = before_a_box("r682_side", Direction::South);
    let on_top = Vec3::new(4.5, 65.0, 4.0);
    session.entities.set_boat(WoodType::Oak, on_top, 0.0);
    assert!(press_opens(&mut session), "the lid goes to the south");
    let south = Vec3::new(4.5, 64.0, 5.9);
    session.entities.set_boat(WoodType::Oak, south, 0.0);
    assert!(!press_opens(&mut session));
  }

  #[test]
  fn r682_a_cow_on_a_shulker_box_does_not_hold_its_lid() {
    let mut session = before_a_box("r682_cow", Direction::Up);
    session
      .entities
      .summon(
        MobKind::Cow,
        Vec3::new(4.5, 65.0, 4.5),
        SpawnReason::Command,
        &session.world,
        &mut session.rng,
      )
      .expect("the spot is free");
    assert!(press_opens(&mut session));
  }

  #[test]
  fn r682_a_boat_holds_no_lid_of_a_chest() {
    let mut session = session_in(&scratch("r682_chest"));
    put(&mut session, AT, BlockKind::Chest);
    let on_top = Vec3::new(4.5, 64.875, 4.5);
    session.entities.set_boat(WoodType::Oak, on_top, 0.0);
    session.player.menu = Some(haiku_items::Menu::chest(vec![AT]));
    session.hold_lid_shut();
    assert!(session.player.menu.is_some());
  }

  /// A dispenser at `AT` that looks toward `way` and holds `item` alone.
  fn load_dispenser(session: &mut Session, way: Direction, item: ItemStack) {
    let blocks = &Content::get().blocks;
    let state = blocks.default_state(BlockKind::Dispenser);
    let state =
      blocks.with_value(state, PropertyKey::Facing, way.index() as u8);
    session
      .world
      .set_block(AT, state, SetBlockFlags::RAW)
      .expect("the cell lies in a loaded chunk");
    let mut grid = Container::new(9);
    *grid.slot_mut(4) = Some(item);
    session.block_entities.remove(AT);
    session
      .block_entities
      .insert(AT, BlockEntity::Dispenser(grid));
  }

  /// Runs the action of the dispenser at `AT`, with the player's box at
  /// `player`.
  fn fire(session: &mut Session, player: Aabb) {
    dispense(
      AT,
      &mut session.world,
      &mut session.block_entities,
      &mut session.entities,
      &mut session.rng,
      player,
    );
  }

  /// The box of a player whose feet are at `feet`.
  fn body_at(feet: Vec3) -> Aabb {
    Aabb::of_body(feet, 0.6, 1.8)
  }

  #[test]
  fn r681_a_dispenser_sets_a_box_down_with_its_lid_away_from_it() {
    let c = Content::get();
    let mut session = session_in(&scratch("r681_dispenser"));
    let kind = BlockKind::DyedShulkerBox(DyeColor::Lime);
    let mut slots = vec![None; 27];
    slots[3] = Some(stack(ItemKind::Diamond, 7));
    let full = stack(ItemKind::Block(kind), 1).with_contents(slots, c);
    let far = body_at(Vec3::new(0.5, 80.0, 0.5));
    for way in Direction::ALL {
      load_dispenser(&mut session, way, full.clone());
      fire(&mut session, far);
      let front = AT.offset(way);
      let state = session.world.block(front).expect("loaded");
      assert_eq!(c.blocks.kind_of(state), kind, "{way:?}");
      let facing = c.blocks.value(state, PropertyKey::Facing);
      assert_eq!(facing, Some(way.index() as u8), "{way:?}");
      let Some(BlockEntity::Chest(store)) =
        session.block_entities.get(front)
      else {
        panic!("the box toward {way:?} holds its stacks");
      };
      assert_eq!(store.slot(3), Some(&stack(ItemKind::Diamond, 7)));
      assert!(dropped(&session).is_empty(), "nothing is thrown out");
    }
  }

  #[test]
  fn r681_a_box_that_finds_no_room_is_thrown_out_as_an_item() {
    let c = Content::get();
    let mut session = session_in(&scratch("r681_no_room"));
    let item = stack(ItemKind::Block(BlockKind::ShulkerBox), 1);
    let front = AT.offset(Direction::North);
    // The player stands in the cell.
    load_dispenser(&mut session, Direction::North, item.clone());
    fire(&mut session, body_at(Vec3::new(4.5, 64.0, 3.5)));
    assert_eq!(session.world.block(front), Some(BlockStateId::AIR));
    assert_eq!(dropped(&session), vec![item.clone()]);
    // A stone is in it.
    put(&mut session, front, BlockKind::Rock(RockKind::Stone));
    load_dispenser(&mut session, Direction::North, item.clone());
    let far = body_at(Vec3::new(0.5, 80.0, 0.5));
    fire(&mut session, far);
    assert_eq!(dropped(&session).len(), 2);
    // Any other block is thrown out as before.
    let open = AT.offset(Direction::South);
    let stone = stack(ItemKind::Block(BlockKind::Rock(RockKind::Stone)), 1);
    load_dispenser(&mut session, Direction::South, stone);
    fire(&mut session, far);
    assert_eq!(session.world.block(open), Some(BlockStateId::AIR));
    assert_eq!(dropped(&session).len(), 3);
    let boxed = c.items.id(ItemKind::Block(BlockKind::ShulkerBox));
    let boxes = dropped(&session).iter().filter(|s| s.item == boxed).count();
    assert_eq!(boxes, 2);
  }
}
