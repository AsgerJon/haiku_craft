//! The homes of the player and the place in which he stands after a dream
//! (docs/aether_design.md, 7 and 8.4; R618).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{
  BedPart, BlockKind, BlockStateId, Content, DamageSource, DamageType,
  DyeColor, PropertyKey, RockKind,
};
use haiku_core::{
  BlockPos, ChunkPos, DimensionId, DimensionType, Direction, Rng, Vec3,
};
use haiku_items::BlockEntities;
use haiku_player::{
  waking_spot, GameMode, Home, Player, PlayerEvent, PlayerInput,
  PlayerTickContext, RespawnPoint, SleepRefusal,
};
use haiku_world::{Chunk, SetBlockFlags, World};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The head half of the bed, or the anchor.
const AT: BlockPos = BlockPos::new(8, 65, 9);

/// The foot half of the bed, north of its head.
const FOOT: BlockPos = BlockPos::new(8, 65, 8);

/// The stone of the floor and of the walls.
const STONE: BlockKind = BlockKind::Rock(RockKind::Stone);

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// A world of `dimension` with one chunk and a stone floor in layer 64.
fn floor(dimension: DimensionType) -> World {
  let heights = dimension.heights;
  let mut w = World::new_in(dimension, 1, Rng::new(1), Content::get());
  w.insert_chunk(Chunk::new(ChunkPos::new(0, 0), heights));
  for x in 0..16 {
    for z in 0..16 {
      set(&mut w, BlockPos::new(x, 64, z), STONE);
    }
  }
  w
}

/// Writes `state` at `at`.
fn put(w: &mut World, at: BlockPos, state: BlockStateId) {
  w.set_block(at, state, SetBlockFlags::RAW)
    .expect("the chunk is loaded");
}

/// Sets the block at `at` to the default state of `kind`.
fn set(w: &mut World, at: BlockPos, kind: BlockKind) {
  put(w, at, Content::get().blocks.default_state(kind));
}

/// The kind of the block at `at`.
fn kind(w: &World, at: BlockPos) -> BlockKind {
  let state = w.block(at).expect("the chunk is loaded");
  Content::get().blocks.kind_of(state)
}

/// A floor of the Overworld with a bed whose head is at `AT`, and its
/// respawn point.
fn bedroom() -> (World, RespawnPoint) {
  let mut w = floor(DimensionType::OVERWORLD);
  let blocks = &Content::get().blocks;
  let bed = blocks.default_state(BlockKind::Bed(DyeColor::Red));
  // Member 2 of `Direction::HORIZONTAL` is south, the way the foot points
  // to its head.
  let bed = blocks.with_value(bed, PropertyKey::HorizontalFacing, 2);
  for (cell, part) in [(FOOT, BedPart::Foot), (AT, BedPart::Head)] {
    let half = blocks.with_value(bed, PropertyKey::BedPart, part.index());
    put(&mut w, cell, half);
  }
  (w, RespawnPoint::bed(AT, 90.0))
}

/// A floor of the Nether with an anchor of `charges` charges at `AT`, and
/// its respawn point.
fn sanctuary(charges: u8) -> (World, RespawnPoint) {
  let mut w = floor(DimensionType::NETHER);
  let blocks = &Content::get().blocks;
  let anchor = blocks.default_state(BlockKind::RespawnAnchor);
  let anchor = blocks.with_value(anchor, PropertyKey::Charges, charges);
  put(&mut w, AT, anchor);
  (w, RespawnPoint::anchor(AT, 90.0))
}

/// A survival player beside `AT` whose respawn point is `point`.
fn sleeper(point: RespawnPoint) -> Player {
  let feet = Vec3::new(8.5, 65.0, 7.0);
  let mut p = Player::new(feet, GameMode::Survival, Content::get());
  p.respawn = Some(point);
  p
}

/// The feet of one who stands in the middle of the cell `at`.
fn feet_in(at: BlockPos) -> Vec3 {
  at.center() - Vec3::new(0.0, 0.5, 0.0)
}

/// Runs one tick of `p` in `w` with `input`.
fn tick(p: &mut Player, w: &mut World, input: &PlayerInput) {
  let mut ctx = PlayerTickContext {
    world: w,
    block_entities: &mut BlockEntities::new(),
    target: None,
    entity_boxes: &[],
    rng: &mut Rng::new(618),
    enchant_seed: 0,
  };
  let events: Vec<PlayerEvent> = p.tick(input, &mut ctx);
  assert!(events.is_empty(), "{events:?}");
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[test]
fn r618_he_wakes_where_a_respawn_would_set_him() {
  for (w, point) in [bedroom(), sanctuary(2)] {
    let spot = sleeper(point).respawn_spot(&w);
    assert!(spot.is_some(), "{point:?}");
    assert_eq!(waking_spot(&w, point), spot, "{point:?}");
  }
}

#[test]
fn r618_nobody_wakes_where_the_bed_or_the_anchor_is_gone() {
  let (mut w, point) = bedroom();
  set(&mut w, AT, STONE);
  assert_eq!(waking_spot(&w, point), None);
  let (mut w, point) = sanctuary(2);
  set(&mut w, AT, BlockKind::Air);
  assert_eq!(waking_spot(&w, point), None);
}

#[test]
fn r618_a_walled_in_bed_still_has_a_waking_spot() {
  let (mut w, point) = bedroom();
  for x in 7..=9 {
    for z in 7..=10 {
      for y in 65..=66 {
        let at = BlockPos::new(x, y, z);
        if kind(&w, at) == BlockKind::Air && (x, z) != (AT.x, AT.z) {
          set(&mut w, at, STONE);
        }
      }
    }
  }
  assert_eq!(sleeper(point).respawn_spot(&w), None, "all four sides");
  // Two blocks to the side lies the nearest place before the wall.
  let before = feet_in(BlockPos::new(6, 65, 9));
  assert_eq!(waking_spot(&w, point), Some(before));
  // With stone in all of its reach he stands on the mattress.
  for x in 4..=12 {
    for z in 5..=13 {
      for y in 65..=69 {
        let at = BlockPos::new(x, y, z);
        if kind(&w, at) == BlockKind::Air {
          set(&mut w, at, STONE);
        }
      }
    }
  }
  let on_it = feet_in(AT) + Vec3::new(0.0, 9.0 / 16.0, 0.0);
  assert_eq!(waking_spot(&w, point), Some(on_it));
}

#[test]
fn r618_nobody_wakes_in_what_hurts() {
  let beside = [Direction::East, Direction::South, Direction::West];
  // The nearest place that is not beside the head: beside the foot.
  let free = Some(feet_in(BlockPos::new(7, 65, 8)));
  for hurts in [
    BlockKind::Lava,
    BlockKind::Fire,
    BlockKind::Campfire,
    BlockKind::SoulCampfire,
    BlockKind::Cactus,
    BlockKind::SweetBerryBush,
  ] {
    let (mut w, point) = bedroom();
    for side in beside {
      set(&mut w, AT.offset(side), hurts);
    }
    assert_eq!(waking_spot(&w, point), free, "{hurts:?}");
  }
  for hurts in [BlockKind::MagmaBlock, BlockKind::Cactus] {
    let (mut w, point) = bedroom();
    for side in beside {
      set(&mut w, AT.offset(side).offset(Direction::Down), hurts);
    }
    assert_eq!(waking_spot(&w, point), free, "a floor of {hurts:?}");
  }
}

#[test]
fn r618_a_blocked_anchor_beside_lava_sets_nobody_into_it() {
  let (mut w, point) = sanctuary(3);
  for side in Direction::HORIZONTAL {
    set(&mut w, AT.offset(side), STONE);
    set(&mut w, AT.offset(side).offset(Direction::Up), STONE);
  }
  // The place on top of it, which a respawn takes, stands in lava, and so
  // do the corners round it.
  for (dx, dy, dz) in
    [(0, 1, 0), (1, 0, 1), (1, 0, -1), (-1, 0, 1), (-1, 0, -1)]
  {
    set(&mut w, AT.add(dx, dy, dz), BlockKind::Lava);
  }
  let in_lava = Some(feet_in(AT.offset(Direction::Up)));
  assert_eq!(sleeper(point).respawn_spot(&w), in_lava);
  let spot = waking_spot(&w, point);
  assert_eq!(spot, Some(feet_in(AT.add(-2, 0, 0))));
}

#[test]
fn r618_an_empty_anchor_wakes_him_and_a_full_one_keeps_its_charges() {
  for charges in [0, 1, 4] {
    let (w, point) = sanctuary(charges);
    let spot = waking_spot(&w, point).expect("the anchor stands");
    assert_eq!(spot.y, 65.0);
    let state = w.block(AT).expect("the chunk is loaded");
    let left = Content::get().blocks.value(state, PropertyKey::Charges);
    assert_eq!(left, Some(charges), "nobody died");
    // A respawn asks for a charge as before.
    let spot = sleeper(point).respawn_spot(&w);
    assert_eq!(spot.is_some(), charges > 0);
  }
}

#[test]
fn r618_a_bed_is_a_home_as_soon_as_it_sets_the_point() {
  let (mut w, _) = bedroom();
  w.clock.set(3 * 24_000 + 6_000);
  let feet = Vec3::new(8.5, 65.0, 7.0);
  let mut p = Player::new(feet, GameMode::Survival, Content::get());
  p.body.yaw = 45.0;
  let refused = p.start_sleeping(AT, false, &mut w);
  assert_eq!(refused, Err(SleepRefusal::NotPossibleNow), "it is day");
  let point = RespawnPoint::bed(AT, 45.0);
  assert_eq!(p.respawn, Some(point));
  let home = Home {
    point,
    day: Some(3),
  };
  assert_eq!(p.homes.at(DimensionId::Overworld, AT), Some(&home));
  assert!(!p.homes.older, "it is no older file");
}

#[test]
fn r618_the_use_of_a_charged_anchor_makes_it_a_home() {
  let (mut w, _) = sanctuary(1);
  w.clock.set(7 * 24_000);
  let feet = Vec3::new(8.5, 65.0, 7.5);
  let mut p = Player::new(feet, GameMode::Survival, Content::get());
  let press = PlayerInput {
    use_item: true,
    use_held: true,
    pitch: 35.0,
    ..PlayerInput::default()
  };
  let events = {
    let mut ctx = PlayerTickContext {
      world: &mut w,
      block_entities: &mut BlockEntities::new(),
      target: None,
      entity_boxes: &[],
      rng: &mut Rng::new(618),
      enchant_seed: 0,
    };
    p.tick(&press, &mut ctx)
  };
  let told = PlayerEvent::RespawnSet { pos: AT };
  assert!(events.contains(&told), "{events:?}");
  let home = p.homes.at(DimensionId::Nether, AT).expect("it is a home");
  assert_eq!(home.day, Some(7));
  assert_eq!(p.respawn, Some(home.point));
}

#[test]
fn r618_nothing_hurts_the_sheltered_but_what_nothing_stops() {
  let (mut w, point) = bedroom();
  let mut rng = Rng::new(618);
  for blow in DamageType::ALL {
    let mut p = sleeper(point);
    p.sheltered = true;
    let src = DamageSource::new(blow);
    let dealt = p.hurt(&src, 5.0, &mut w, &mut rng).dealt;
    let reaches = blow.bypasses_invulnerability();
    assert_eq!(dealt > 0.0, reaches, "{blow:?}");
    assert_eq!(p.health < 20.0, reaches, "{blow:?}");
    if !reaches {
      assert_eq!(p.body.velocity, Vec3::ZERO, "{blow:?} pushes him");
    }
  }
}

#[test]
fn r618_the_shelter_ends_when_he_strikes_or_uses_something() {
  let strike = PlayerInput {
    attack: true,
    ..PlayerInput::default()
  };
  let press = PlayerInput {
    use_item: true,
    ..PlayerInput::default()
  };
  let walk = PlayerInput {
    forward: 1.0,
    jump: true,
    ..PlayerInput::default()
  };
  for (input, ends) in [(strike, true), (press, true), (walk, false)] {
    let (mut w, point) = bedroom();
    let mut p = sleeper(point);
    p.sheltered = true;
    // In the bed the press is not his: he lies still.
    p.wake_in(AT);
    tick(&mut p, &mut w, &input);
    assert!(p.sheltered, "{input:?} in the bed");
    let mut p = sleeper(point);
    p.sheltered = true;
    // He looks up, so there is nothing before his hand.
    let input = PlayerInput {
      pitch: -90.0,
      ..input
    };
    tick(&mut p, &mut w, &input);
    assert_eq!(p.sheltered, !ends, "{input:?}");
  }
}
