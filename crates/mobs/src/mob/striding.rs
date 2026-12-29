//! How a villager walks: the stride that its day gives it becomes the input
//! of its body (villager document, section 7; R574, R577).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{MobDef, MobKind};
use haiku_core::Vec3;
use haiku_player::Body;
use haiku_world::World;

use super::{face, Mob, CREATURE_PACE};
use crate::stride::Stride;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The share of its roster speed at which a villager walks and runs: about
/// 2.7 blocks a second on foot instead of 5.5.
///
/// APPROX: the villager document gives no speed. The 0.5 of its roster row
/// (L3506) would be a quarter faster than a walking player, and the owner
/// found creatures too fast before (R509). This one figure is there for him
/// to tune.
const VILLAGER_PACE: f64 = 0.5;

/// How much faster a villager runs from something than it walks (villager
/// document, 13.1, marked (V) there; R576).
const RUN_FACTOR: f64 = 1.5;

/// How far the end of a step must be for the body to turn to it, in blocks.
/// Nearer than that it would spin on the spot.
const TURN_FROM: f64 = 0.3;

/// The speed upward of a villager that wades to a bank, in blocks a tick
/// (APPROX, R594): what a wall gave every body in water before. One cell of
/// water takes the jump away, and it does not swim there.
const WADE_UP: f64 = 0.3;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Mob {
  /// The speed at which a creature of the row `def` walks about: that of
  /// its row, and a part of it for a villager.
  pub(super) fn gait(&self, def: &MobDef) -> f64 {
    if self.kind == MobKind::Villager {
      def.movement_speed * VILLAGER_PACE
    } else {
      def.movement_speed
    }
  }

  /// The speed `speed` as `Body::travel` takes it. Speed and Slowness
  /// change the pace of a creature as they change the player's (Spec
  /// 10.9.2; R548).
  pub(super) fn travel_speed(&self, speed: f64) -> f64 {
    speed * CREATURE_PACE * self.effects.movement_factor()
  }

  /// What the day of a villager wants of its body in this tick. `None` for
  /// every other creature, and for a villager before its first tick.
  pub(super) fn stride(&self) -> Option<Stride> {
    self.villager.as_ref()?.day.stride
  }

  /// The input and the speed that carry out `stride` at `speed`, or at
  /// `RUN_FACTOR` times that when it is hurried.
  ///
  /// The body comes to rest on the point it walks to, and brakes without
  /// turning round: the input makes up the difference between the velocity
  /// it has and the one that ends there. A push at full strength would
  /// carry a body that steps off an edge a block too far. A creature that
  /// reels from a blow neither jumps nor climbs.
  pub(super) fn take_stride(
    &self,
    stride: Stride,
    body: &mut Body,
    w: &World,
    speed: f64,
  ) -> (Vec3, f64) {
    let speed = if stride.hurried { speed * RUN_FACTOR } else { speed };
    let still = Vec3::new(0.0, if stride.swim { 1.0 } else { 0.0 }, 0.0);
    if let Some(lift) = stride.lift.filter(|_| self.reeling == 0) {
      // A way down a ladder is no fall.
      body.velocity.y = lift;
      body.fall_distance = 0.0;
    }
    let Some(to) = stride.toward else {
      if let Some(at) = stride.look {
        face(body, at.x - body.pos.x, at.z - body.pos.z);
      }
      return (still, speed);
    };
    let away = to - body.pos;
    if away.horizontal_length() > TURN_FROM {
      face(body, away.x, away.z);
    }
    if stride.jump
      && self.reeling == 0
      && !body.jump(w)
      && body.in_water
    {
      body.velocity.y = WADE_UP;
    }
    let (keep, push) = body.walk_response(w, self.travel_speed(speed));
    if push <= 0.0 {
      // Slowness can leave no speed at all.
      return (still, speed);
    }
    let x = (away.x * (1.0 - keep) - body.velocity.x) / push;
    let z = (away.z * (1.0 - keep) - body.velocity.z) / push;
    let share = 1.0 / x.hypot(z).max(1.0);
    // The way back from a push along the axes of the world to one along the
    // look, which `Body::travel` turns by the yaw.
    let (sin, cos) = f64::from(body.yaw).to_radians().sin_cos();
    let input = Vec3::new(
      share * (x * cos + z * sin),
      still.y,
      share * (z * cos - x * sin),
    );
    (input, speed)
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::nav_view::NavView;
  use crate::route::Route;
  use crate::stand::tests::{put, put_state, room, villager_body, ADULT};
  use crate::stand::Stand;
  use crate::step_rules::StepRules;
  use crate::walk::stride_to;
  use haiku_content::{
    BlockKind, BlockStateId, Content, DyeColor, Half, PropertyKey,
    RockKind, SlabType, WoodType,
  };
  use haiku_core::{BlockPos, Rng};

  /// A villager, without a store.
  fn villager() -> Mob {
    Mob::new(MobKind::Villager, Content::get(), &mut Rng::new(4))
  }

  #[test]
  fn r574_a_villager_walks_at_half_the_speed_of_its_row() {
    let c = Content::get();
    let def = c.mob(MobKind::Villager);
    assert_eq!(villager().gait(def), 0.25);
    let cow = Mob::new(MobKind::Cow, c, &mut Rng::new(4));
    let row = c.mob(MobKind::Cow);
    assert_eq!(cow.gait(row), row.movement_speed);
  }

  #[test]
  fn r574_a_stride_ends_on_its_mark_from_every_side() {
    // Whichever way the body looks, it comes to rest on the mark, at about
    // 2.7 blocks a second.
    let w = room();
    let mob = villager();
    let mark = Vec3::new(8.5, 64.0, 8.5);
    let stride = Stride {
      toward: Some(mark),
      ..Stride::default()
    };
    for (x, z) in [(3.5, 8.5), (12.5, 12.5), (8.5, 4.5), (6.5, 11.5)] {
      let mut body = villager_body(Vec3::new(x, 64.0, z));
      let mut fastest = 0.0_f64;
      for _ in 0..100 {
        let before = body.pos;
        let (input, speed) = mob.take_stride(stride, &mut body, &w, 0.25);
        body.travel(&w, input, mob.travel_speed(speed), false);
        fastest = fastest.max((body.pos - before).horizontal_length());
      }
      let off = (body.pos - mark).horizontal_length();
      assert!(off < 0.01, "{off} blocks off from ({x}, {z})");
      assert!((0.13..0.14).contains(&fastest), "{fastest} from ({x}, {z})");
    }
  }

  /// The state of `kind` with the values `set`.
  fn state(kind: BlockKind, set: &[(PropertyKey, u8)]) -> BlockStateId {
    let blocks = &Content::get().blocks;
    let first = blocks.default_state(kind);
    set.iter().fold(first, |s, &(key, value)| {
      blocks.with_value(s, key, value)
    })
  }

  /// Sets a random block, hole or pool into each column of the test room
  /// from (4, 4) to (9, 9), and a ceiling two cells or a little more over
  /// the floor into some of them.
  fn scatter(w: &mut World, rng: &mut Rng) {
    let oak = WoodType::Oak;
    let side = PropertyKey::HorizontalFacing;
    let half = PropertyKey::Half;
    let (low, high) = (Half::Bottom.index(), Half::Top.index());
    let air = BlockStateId::AIR;
    let stone = state(BlockKind::Rock(RockKind::Stone), &[]);
    let water = state(BlockKind::Water, &[]);
    let slab = |kind: SlabType| {
      let set = [(PropertyKey::SlabType, kind.index())];
      state(BlockKind::WoodSlab(oak), &set)
    };
    let stair = |f: u8, up: u8| {
      state(BlockKind::WoodStairs(oak), &[(side, f), (half, up)])
    };
    let flap = |f: u8, open: u8| {
      let set = [(side, f), (half, low), (PropertyKey::Open, open)];
      state(BlockKind::WoodTrapdoor(oak), &set)
    };
    for x in 4..10 {
      for z in 4..10 {
        for y in 61..70 {
          let ground = y == 62 || y == 63;
          put_state(w, (x, y, z), if ground { stone } else { air });
        }
        let choice = rng.below(16);
        let f = rng.below(4) as u8;
        let column = match choice {
          0 => vec![(64, stone)],
          1 => vec![(64, stone), (65, stone)],
          2 => vec![(64, slab(SlabType::Bottom))],
          3 => vec![(64, stair(f, low))],
          4 => vec![(63, air)],
          5 => vec![(64, state(BlockKind::Fence(oak), &[]))],
          6 => vec![(64, state(BlockKind::Ladder, &[(side, f)]))],
          7 => vec![(64, flap(f, 1))],
          8 => vec![(64, flap(f, 0))],
          9 => vec![(63, state(BlockKind::Farmland, &[]))],
          10 => vec![(64, state(BlockKind::Bed(DyeColor::Red), &[]))],
          11 => vec![(64, stone), (65, slab(SlabType::Bottom))],
          12 => vec![(64, stair(f, high))],
          13 => vec![(63, water)],
          14 => vec![(63, water), (62, water), (61, stone)],
          _ => vec![],
        };
        for (y, s) in column {
          put_state(w, (x, y, z), s);
        }
        if rng.below(6) == 0 {
          put_state(w, (x, 66, z), stone);
        } else if rng.below(6) == 0 {
          put_state(w, (x, 66, z), slab(SlabType::Top));
        }
      }
    }
  }

  /// Whether a villager that stands at `from` comes to `to`, in the next
  /// column, within 120 ticks, and touches no third column on its way.
  fn makes_it(w: &World, from: Stand, to: Stand) -> bool {
    let mob = villager();
    let view = NavView::new(w);
    let mut route = Route::along(vec![from, to]);
    route.advance();
    let (start, end) = (from.feet(), to.feet());
    let middle = (start + end) * 0.5;
    // A body 0.6 wide has 0.2 to spare on both sides of a cell.
    let spare = |d: f64| d.abs() * 0.5 + 0.2 + 1e-6;
    let mut body = villager_body(start);
    body.on_ground = !from.afloat;
    for _ in 0..120 {
      body.update_fluids(w);
      let aim = route.aim(&view).expect("the end of the step");
      if aim.met_by(&body) {
        return true;
      }
      let cell = BlockPos::containing(body.pos);
      let stride = Stride {
        swim: body.in_water && view.is_deep(cell),
        ..stride_to(&body, aim.at)
      };
      let (input, speed) = mob.take_stride(stride, &mut body, w, 0.25);
      body.travel(w, input, mob.travel_speed(speed), false);
      let off = body.pos - middle;
      let strays = off.x.abs() > spare(end.x - start.x)
        || off.z.abs() > spare(end.z - start.z);
      if strays {
        return false;
      }
    }
    false
  }

  #[test]
  fn r577_the_body_makes_every_step_that_the_careful_rules_allow() {
    // The rules read a table and the body the shapes of the blocks. A step
    // on which they disagree leaves a villager pushing at a corner.
    let rules = StepRules::careful(1.95);
    let mut w = room();
    let mut rng = Rng::new(577);
    let near = |at: BlockPos| {
      (3..11).contains(&at.x) && (3..11).contains(&at.z)
    };
    let mut made = 0;
    for world in 0..24 {
      scatter(&mut w, &mut rng);
      let view = NavView::new(&w);
      let mut places = Vec::new();
      for x in 3..11 {
        for z in 3..11 {
          let surface = BlockPos::new(x, 63, z);
          if view.is_deep(surface) {
            places.push(Stand::afloat(surface));
          }
          for y in 63..=67 {
            let cell = BlockPos::new(x, y, z);
            places.extend(Stand::in_cell(&view, cell, ADULT));
          }
        }
      }
      let mut next = 0;
      while let Some(&from) = places.get(next) {
        next += 1;
        for step in rules.steps_from(&view, from).into_iter().flatten() {
          let to = step.to;
          if near(to.cell) && !places.contains(&to) {
            places.push(to);
          }
          let made_it = makes_it(&w, from, to);
          assert!(made_it, "world {world}: from {from:?} to {to:?}");
          made += 1;
        }
      }
    }
    assert!(made > 3_000, "{made} steps");
  }

  #[test]
  fn r577_a_lift_climbs_a_ladder_up_and_down_without_a_fall() {
    // Villager document 16.4.
    let mut w = room();
    for y in 64..=67 {
      put(&mut w, (4, y, 2), BlockKind::Ladder);
    }
    let mut mob = villager();
    let mut body = villager_body(Vec3::new(4.5, 64.0, 2.5));
    for (lift, height) in [(0.2, 66.0), (-0.15, 64.5)] {
      let stride = Stride {
        toward: Some(Vec3::new(4.5, height, 2.5)),
        lift: Some(lift),
        ..Stride::default()
      };
      for _ in 0..10 {
        let (input, speed) = mob.take_stride(stride, &mut body, &w, 0.25);
        body.travel(&w, input, mob.travel_speed(speed), false);
      }
      assert!((body.pos.y - height).abs() < 1e-9, "{}", body.pos.y);
      assert_eq!(body.fall_distance, 0.0);
    }
    mob.reeling = 5;
    body.velocity = Vec3::ZERO;
    let stride = Stride {
      lift: Some(0.2),
      ..Stride::default()
    };
    mob.take_stride(stride, &mut body, &w, 0.25);
    assert_eq!(body.velocity.y, 0.0, "it reels from a blow");
  }

  #[test]
  fn r574_a_standing_villager_turns_to_what_it_looks_at() {
    let w = room();
    let mut body = villager_body(Vec3::new(8.5, 64.0, 8.5));
    let stride = Stride {
      look: Some(Vec3::new(8.5, 65.0, 4.5)),
      ..Stride::default()
    };
    let (input, _) = villager().take_stride(stride, &mut body, &w, 0.25);
    assert_eq!(input, Vec3::ZERO);
    assert_eq!(body.yaw.abs(), 180.0, "it faces north");
  }

  #[test]
  fn r576_a_villager_runs_half_as_fast_again_and_stops_on_its_mark() {
    // Villager document 13.1: 1.5 times its walking speed.
    let w = room();
    let mob = villager();
    let mark = Vec3::new(12.5, 64.0, 8.5);
    let stride = Stride {
      toward: Some(mark),
      hurried: true,
      ..Stride::default()
    };
    let mut body = villager_body(Vec3::new(3.5, 64.0, 8.5));
    let mut fastest = 0.0_f64;
    for _ in 0..100 {
      let before = body.pos;
      let (input, speed) = mob.take_stride(stride, &mut body, &w, 0.25);
      assert_eq!(speed, 0.375);
      body.travel(&w, input, mob.travel_speed(speed), false);
      fastest = fastest.max((body.pos - before).horizontal_length());
    }
    assert!((body.pos - mark).horizontal_length() < 0.01);
    assert!((0.195..0.21).contains(&fastest), "{fastest}");
  }
}
