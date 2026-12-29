//! EnderPearl: a thrown ender pearl that teleports the thrower to the point
//! where it lands (Spec 8.x, L3843). Its flight follows the arrow's ray
//! step: a block on the way stops it. The thrower arrives beside the face
//! that was hit, clear of the blocks (R572, `arrival`).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{Aabb, BlockPos, Direction, Vec3};
use haiku_player::{Body, BodyParams, Pose};
use haiku_world::{BlockHit, FluidMode, World};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The downward pull per tick of a thrown pearl (L3843).
pub const GRAVITY: f64 = 0.03;

/// The air drag per tick of a thrown pearl (APPROX: the spec gives the drag
/// of the snowball row, L3844, and no drag for the pearl itself).
const AIR_DRAG: f64 = 0.99;

/// The most ticks a pearl flies before it is removed (APPROX, own).
pub const MAX_FLIGHT: u32 = 600;

/// The side of a pearl's box in blocks (APPROX, own).
const PEARL_SIZE: f64 = 0.25;

/// The fall damage on arrival (L3843). It is counted as a fall, so in the
/// End, where no fall hurts, an arrival costs nothing (R626).
pub const ARRIVAL_DAMAGE: f32 = 5.0;

/// The gap between the thrower's box and the face that the pearl hit, in
/// blocks, so that rounding leaves no overlap (APPROX, own, R572).
const CLEARANCE: f64 = 0.001;

/// The height of the collision box of a closed gate, a fence and a wall, in
/// blocks (24 pixels, L1555; for a fence and a wall APPROX, as in the shapes
/// of crates/content). A pearl meets their outline, which is at most one
/// block high (R572).
const BARRIER_HEIGHT: f64 = 1.5;

/// The steps on x and z from a cell to the eight cells around it (R572).
const AROUND: [(f64, f64); 8] = [
  (-1.0, 0.0),
  (1.0, 0.0),
  (0.0, -1.0),
  (0.0, 1.0),
  (-1.0, -1.0),
  (-1.0, 1.0),
  (1.0, -1.0),
  (1.0, 1.0),
];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A thrown ender pearl in flight.
#[derive(Clone, Debug, PartialEq)]
pub struct EnderPearl {
  /// The ticks flown so far.
  pub flight: u32,
  /// Whether it is the Super Ender Pearl, which one sees by its colour
  /// alone (R725). It is not saved: one that was in the air when the world
  /// was closed looks like a plain one for the rest of its way.
  pub lasts: bool,
}

/// What one tick of a pearl's flight did.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PearlStep {
  /// The pearl is still in the air.
  Flying,
  /// The pearl stopped against a block, and the thrower's feet arrive at
  /// this point (R572: `arrival`).
  Landed(Vec3),
  /// The pearl ran out of flight without landing.
  Expired,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl EnderPearl {
  /// A pearl that has just been thrown.
  pub fn thrown() -> EnderPearl {
    EnderPearl {
      flight: 0,
      lasts: false,
    }
  }

  /// The Super Ender Pearl that has just been thrown (R725).
  pub fn super_thrown() -> EnderPearl {
    EnderPearl {
      flight: 0,
      lasts: true,
    }
  }

  /// A pearl that has flown `flight` ticks, as a saved one comes back.
  pub fn resumed(flight: u32) -> EnderPearl {
    EnderPearl {
      flight,
      lasts: false,
    }
  }

  /// The body of a pearl: a small box that falls under its gravity.
  pub fn body_params() -> BodyParams {
    BodyParams {
      width: PEARL_SIZE,
      height: PEARL_SIZE,
      eye_height: 0.0,
      gravity: GRAVITY,
      step_height: 0.0,
      fall_immune: true,
      fire_immune: false,
    }
  }

  /// Flies the pearl by one tick. A block on the way stops it at the hit
  /// point, and a thrower of the size `thrower` arrives there. Otherwise
  /// it moves, drags, and falls, as fast as the dimension lets it (R626).
  pub fn tick(
    &mut self,
    body: &mut Body,
    w: &World,
    thrower: &BodyParams,
  ) -> PearlStep {
    if self.flight >= MAX_FLIGHT {
      return PearlStep::Expired;
    }
    self.flight += 1;
    let from = body.aabb().center();
    let velocity = body.velocity;
    let to = from + velocity;
    if let Some(hit) = w.raycast(from, to, FluidMode::Ignore) {
      body.pos = body.pos + (hit.point - from);
      body.velocity = Vec3::ZERO;
      return PearlStep::Landed(arrival(w, &hit, thrower));
    }
    body.prev_pos = body.pos;
    body.pos = body.pos + velocity;
    let v = velocity * AIR_DRAG;
    let pull = w.dimension.pull(GRAVITY);
    body.velocity = Vec3::new(v.x, v.y - pull, v.z);
    PearlStep::Flying
  }
}

/// Where the feet of a thrower of the size `thrower` arrive when a pearl
/// met `hit` (R572). A box that overlaps a block is not stopped by it, so
/// feet on the hit point itself let the player walk through the wall.
///
/// The body stands clear of the face: half its width off a side face, its
/// height below a ceiling. When another block is in the way there, it
/// takes the first free of these places: the middle of the cell the pearl
/// stopped in, the place before the face in the middle of that cell, and
/// the eight places just off that cell, the nearest first. The last are
/// for a thin block in its own cell, as a pane in a window is, and count
/// only when a pearl could fly there straight from where it stopped, so
/// none lies behind a wall. Each is tried at the height of the first place,
/// on the bottom of the cell, with the head at the top of the cell, and
/// over a fence. APPROX: the spec says only that the pearl teleports the
/// thrower (L3843).
fn arrival(w: &World, hit: &BlockHit, thrower: &BodyParams) -> Vec3 {
  // A sleeper's box is tiny, but he stands up where he arrives.
  let (wide, tall, _) = Pose::Standing.size();
  let (width, height) = if thrower.width < wide {
    (wide, tall)
  } else {
    (thrower.width, thrower.height)
  };
  let (nx, ny, nz) = hit.face.offset();
  let normal = Vec3::new(f64::from(nx), f64::from(ny), f64::from(nz));
  let stop = hit.point + normal * CLEARANCE;
  let clear = match hit.face {
    Direction::Up => 0.0,
    Direction::Down => height,
    Direction::North
    | Direction::South
    | Direction::West
    | Direction::East => 0.5 * width,
  };
  let beside = stop + normal * clear;
  let fits = |feet: Vec3| {
    w.collisions(Aabb::of_body(feet, width, height)).is_empty()
  };
  if fits(beside) {
    return beside;
  }
  let cell = BlockPos::containing(stop);
  let middle = cell.center();
  let across = Vec3::new(
    if nx == 0 { middle.x } else { beside.x },
    beside.y,
    if nz == 0 { middle.z } else { beside.z },
  );
  let off = 0.5 + CLEARANCE + 0.5 * width;
  let mut around: Vec<Vec3> = AROUND
    .into_iter()
    .map(|(x, z)| middle + Vec3::new(x * off, 0.0, z * off))
    .filter(|spot| {
      let way = Vec3::new(spot.x, stop.y, spot.z);
      w.raycast(stop, way, FluidMode::Ignore).is_none()
    })
    .collect();
  around.sort_by(|a, b| {
    let far = |spot: Vec3| (spot - stop).length_sq();
    far(*a).total_cmp(&far(*b))
  });
  let floor = f64::from(cell.y);
  let head_under = floor + 1.0 - CLEARANCE - height;
  // The fence, wall or gate is the block the pearl came down on, or it
  // stands below the cell and reaches into it.
  let barrier = if hit.face == Direction::Up {
    hit.pos.y
  } else {
    cell.y - 1
  };
  let over = f64::from(barrier) + BARRIER_HEIGHT + CLEARANCE;
  for spot in [middle, across].into_iter().chain(around) {
    for y in [beside.y, floor, head_under, over] {
      let feet = Vec3::new(spot.x, y, spot.z);
      if fits(feet) {
        return feet;
      }
    }
  }
  // Nothing there holds the whole body, as in a gap one cell high. The
  // feet stay before the face, and never below the floor of the cell.
  let y = if hit.face == Direction::Down {
    floor
  } else {
    beside.y
  };
  Vec3::new(across.x, y, across.z)
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::natural_spawner::tests::sealed_world;
  use haiku_content::{BlockKind, Content, RockKind, WoodType};
  use haiku_core::DimensionType;
  use haiku_player::{GameMode, Player};
  use haiku_world::SetBlockFlags;

  /// A sealed room, y 64 to 69 of the chunk at the origin, with a stone
  /// wall one block thick at x 8, from the floor to the ceiling (R572).
  fn walled_room() -> World {
    let mut world = sealed_world(BlockKind::Rock(RockKind::Stone));
    for z in 0..16 {
      for y in 64..70 {
        put_stone(&mut world, BlockPos::new(8, y, z));
      }
    }
    world
  }

  /// Puts a block of `kind` at `pos` of a loaded chunk.
  fn put(world: &mut World, pos: BlockPos, kind: BlockKind) {
    let state = world.content().blocks.default_state(kind);
    world
      .set_block(pos, state, SetBlockFlags::DEFAULT)
      .expect("a loaded cell takes a block");
  }

  /// Puts stone at `pos` of a loaded chunk.
  fn put_stone(world: &mut World, pos: BlockPos) {
    put(world, pos, BlockKind::Rock(RockKind::Stone));
  }

  /// The size of a player in `pose`.
  fn size_in(pose: Pose) -> BodyParams {
    let feet = Vec3::new(2.5, 64.0, 2.5);
    let player = Player::new(feet, GameMode::Survival, Content::get());
    let mut size = player.body.params.clone();
    (size.width, size.height, size.eye_height) = pose.size();
    size
  }

  /// Where a thrower of the size `size` arrives when a pearl whose middle
  /// is at `from` flies by `velocity` against a block of `world`.
  fn lands_at(
    world: &World,
    from: Vec3,
    velocity: Vec3,
    size: &BodyParams,
  ) -> Vec3 {
    let feet = from - Vec3::new(0.0, 0.5 * PEARL_SIZE, 0.0);
    let mut body = Body::new(feet, EnderPearl::body_params());
    body.velocity = velocity;
    let step = EnderPearl::thrown().tick(&mut body, world, size);
    let PearlStep::Landed(at) = step else {
      panic!("the pearl met no block: {step:?}");
    };
    at
  }

  /// Where a standing player arrives, as `lands_at` has it. The place must
  /// be free of blocks.
  fn arrives_at(world: &World, from: Vec3, velocity: Vec3) -> Vec3 {
    let size = size_in(Pose::Standing);
    let at = lands_at(world, from, velocity, &size);
    let area = Aabb::of_body(at, size.width, size.height);
    assert!(world.collisions(area).is_empty(), "inside a block: {at:?}");
    at
  }

  /// Checks that `at` is `want` but for rounding.
  fn assert_near(at: Vec3, want: Vec3) {
    assert!((at - want).length() < 1e-6, "{at:?} is not {want:?}");
  }

  /// How far a pearl flies at most over flat ground, thrown from the eye of
  /// one who moves by `moved` a tick (R663).
  fn farthest(moved: Vec3) -> f64 {
    let world = World::new(1, haiku_core::Rng::new(1), Content::get());
    let size = size_in(Pose::Standing);
    let flight = |pitch: i32| {
      let look = Vec3::from_angles(-90.0, -(pitch as f32));
      let mut body = Body::new(Vec3::ZERO, EnderPearl::body_params());
      body.pos.y = size.eye_height;
      body.velocity = look * haiku_player::PEARL_LAUNCH_SPEED + moved;
      let mut pearl = EnderPearl::thrown();
      while body.pos.y > 0.0 {
        let step = pearl.tick(&mut body, &world, &size);
        assert_eq!(step, PearlStep::Flying);
      }
      body.pos.x
    };
    (0..80).map(flight).fold(0.0, f64::max)
  }

  #[test]
  fn r663_pearls_fly_as_far_as_the_playtest_has_it() {
    let up = |y: f64| Vec3::new(0.0, y, 0.0);
    // At the start of a jump one rises 0.42 blocks a tick, and 0.62 with
    // Jump Boost II.
    for (moved, want) in [(0.0, 52.0), (0.42, 66.0), (0.62, 72.0)] {
      let far = farthest(up(moved));
      assert!((far - want).abs() < 3.0, "{moved}: {far}, not {want}");
    }
    assert!(farthest(up(-1.0)) < 30.0, "thrown in a fast fall");
    let run = Vec3::new(0.28, 0.42, 0.0);
    assert!(farthest(run) > farthest(up(0.42)) + 10.0);
  }

  /// How far a pearl rises over the place it is thrown from, straight up in
  /// `dimension`, by one who moves up by `moved` a tick (R694).
  fn rise(dimension: DimensionType, moved: f64) -> f64 {
    let c = Content::get();
    let world = World::new_in(dimension, 1, haiku_core::Rng::new(1), c);
    let size = size_in(Pose::Standing);
    let mut body = Body::new(Vec3::ZERO, EnderPearl::body_params());
    body.velocity.y = haiku_player::PEARL_LAUNCH_SPEED + moved;
    let mut pearl = EnderPearl::thrown();
    let mut top = 0.0;
    while body.velocity.y > 0.0 {
      let step = pearl.tick(&mut body, &world, &size);
      assert_eq!(step, PearlStep::Flying);
      top = f64::max(top, body.pos.y);
    }
    top
  }

  #[test]
  fn r694_a_throw_in_the_end_reaches_four_storeys_of_a_tower() {
    // The storeys of the towers of the stage are 8 layers high, and the
    // glass lies 116 over the ground: he gets there in steps.
    for (moved, end, home) in [(0.0, 34.06, 28.97), (0.42, 51.64, 44.34)] {
      let high = rise(DimensionType::END, moved);
      assert!((high - end).abs() < 0.02, "{moved}: {high} in the End");
      let high = rise(DimensionType::OVERWORLD, moved);
      assert!((high - home).abs() < 0.02, "{moved}: {high} at home");
    }
  }

  #[test]
  fn r572_a_pearl_on_a_wall_leaves_the_player_on_his_side_of_it() {
    // The west face of the wall is at x 8 and the player is 0.6 wide.
    let world = walled_room();
    let from = Vec3::new(6.5, 65.5, 8.5);
    let at = arrives_at(&world, from, Vec3::new(2.0, 0.0, 0.0));
    assert_near(at, Vec3::new(7.699, 65.5, 8.5));
    // A walk at the wall is stopped: it is one block thick, and a box
    // that overlapped it would pass.
    let size = size_in(Pose::Standing);
    let area = Aabb::of_body(at, size.width, size.height);
    let walk = world.move_aabb(area, Vec3::new(2.0, 0.0, 0.0), 0.0);
    assert!(walk.motion.x < 0.01, "he walked {} in", walk.motion.x);
  }

  #[test]
  fn r572_a_pearl_on_the_floor_beside_a_wall_keeps_out_of_the_wall() {
    // It lands 0.1 from the wall, so the player takes the middle of the
    // cell. In the open he stands where the pearl landed.
    let world = walled_room();
    let down = Vec3::new(0.0, -2.0, 0.0);
    let at = arrives_at(&world, Vec3::new(7.9, 65.0, 8.3), down);
    assert_near(at, Vec3::new(7.5, 64.001, 8.5));
    let open = arrives_at(&world, Vec3::new(4.4, 65.0, 8.3), down);
    assert_near(open, Vec3::new(4.4, 64.001, 8.3));
  }

  #[test]
  fn r572_a_pearl_on_the_ceiling_leaves_the_player_below_it() {
    // The ceiling is at y 70 and the player is 1.8 tall.
    let world = walled_room();
    let up = Vec3::new(0.0, 3.0, 0.0);
    let at = arrives_at(&world, Vec3::new(4.5, 68.0, 4.5), up);
    assert_near(at, Vec3::new(4.5, 68.199, 4.5));
  }

  #[test]
  fn r572_a_pearl_high_in_a_low_passage_puts_the_player_in_the_passage() {
    // A roof at y 66 makes the way to the wall two cells high. The pearl
    // hits the wall in the upper cell, where the player does not fit, so
    // his head comes to the top of that cell and his feet 0.2 over the
    // floor.
    let mut world = walled_room();
    for x in 5..8 {
      for z in 7..10 {
        put_stone(&mut world, BlockPos::new(x, 66, z));
      }
    }
    let from = Vec3::new(6.5, 65.7, 8.5);
    let at = arrives_at(&world, from, Vec3::new(2.0, 0.0, 0.0));
    assert_near(at, Vec3::new(7.5, 64.199, 8.5));
  }

  #[test]
  fn r572_a_pearl_on_a_window_leaves_the_player_in_front_of_it() {
    // The pane stands in the middle of its cell, with stone over and under
    // it, so the player has no room before it in the wall.
    let mut world = walled_room();
    put(&mut world, BlockPos::new(8, 65, 8), BlockKind::GlassPane);
    let from = Vec3::new(6.5, 65.5, 8.5);
    let at = arrives_at(&world, from, Vec3::new(2.0, 0.0, 0.0));
    assert_near(at, Vec3::new(7.699, 65.5, 8.5));
  }

  #[test]
  fn r572_a_pearl_on_the_floor_before_bars_stays_on_its_side_of_them() {
    // Bars in place of the wall: the pearl comes down in their own cell,
    // first to the west of them and then to the east.
    let mut world = walled_room();
    for z in 0..16 {
      for y in 64..70 {
        put(&mut world, BlockPos::new(8, y, z), BlockKind::IronBars);
      }
    }
    let down = Vec3::new(0.0, -2.0, 0.0);
    let west = arrives_at(&world, Vec3::new(8.2, 65.0, 8.4), down);
    assert_near(west, Vec3::new(7.699, 64.001, 8.5));
    let east = arrives_at(&world, Vec3::new(8.8, 65.0, 8.4), down);
    assert_near(east, Vec3::new(9.301, 64.001, 8.5));
  }

  #[test]
  fn r572_a_pearl_on_a_fence_puts_the_player_over_it() {
    // The outline is one block high and the collision box half more.
    let mut world = walled_room();
    let fence = BlockKind::Fence(WoodType::Oak);
    put(&mut world, BlockPos::new(4, 64, 4), fence);
    let down = Vec3::new(0.0, -2.0, 0.0);
    let at = arrives_at(&world, Vec3::new(4.5, 66.0, 4.5), down);
    assert_near(at, Vec3::new(4.5, 65.501, 4.5));
  }

  #[test]
  fn r572_a_pearl_under_a_gap_one_cell_high_keeps_the_floor() {
    // A roof at y 65 over the floor at y 64: no place holds the player.
    let mut world = walled_room();
    for x in 2..7 {
      for z in 2..7 {
        put_stone(&mut world, BlockPos::new(x, 65, z));
      }
    }
    let from = Vec3::new(4.5, 64.3, 4.5);
    let up = Vec3::new(0.0, 2.0, 0.0);
    let size = size_in(Pose::Standing);
    let at = lands_at(&world, from, up, &size);
    assert_near(at, Vec3::new(4.5, 64.0, 4.5));
    // The floor holds him: feet inside it would sink through it.
    let area = Aabb::of_body(at, size.width, size.height);
    let fall = world.move_aabb(area, Vec3::new(0.0, -2.0, 0.0), 0.0);
    assert!(fall.motion.y > -0.01, "he sank {}", fall.motion.y);
    // A swimmer is flat enough for the gap, and keeps his own size.
    let flat = lands_at(&world, from, up, &size_in(Pose::Swimming));
    assert_near(flat, Vec3::new(4.5, 64.399, 4.5));
  }

  #[test]
  fn r572_a_pearl_gives_a_sleeper_room_to_stand_up() {
    // A sleeper is 0.2 wide and would fit 0.2 from the wall, but he is 0.6
    // wide once he is awake.
    let world = walled_room();
    let from = Vec3::new(7.8, 65.0, 8.3);
    let down = Vec3::new(0.0, -2.0, 0.0);
    let at = lands_at(&world, from, down, &size_in(Pose::Sleeping));
    assert_near(at, Vec3::new(7.5, 64.001, 8.5));
  }

  #[test]
  fn a_resumed_pearl_keeps_its_flight() {
    assert_eq!(EnderPearl::resumed(7).flight, 7);
    assert_eq!(EnderPearl::thrown().flight, 0);
    assert!(!EnderPearl::thrown().lasts && !EnderPearl::resumed(7).lasts);
    assert!(EnderPearl::super_thrown().lasts);
  }

  #[test]
  fn the_pearl_gravity_is_the_spec_value() {
    assert_eq!(EnderPearl::body_params().gravity, 0.03);
  }
}
