//! What bursts in the story of the dragon: stones, dust, embers, splinters
//! and sparks (docs/dragon_design.md, 10.4 and 24.2; R646, R703).
//!
//! Nothing of a burst is kept from frame to frame. Where its stone `i` is
//! after `t` ticks is a formula of its seed, of `i` and of `t`, so a load or
//! a command shows it as it would have been. Only how soon it is gone hangs
//! on the other bursts too (`crowded`). The stones meet nothing: they fall
//! through the ground, and there the ground hides them.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::f64::consts::TAU;

use haiku_core::{mix64, BlockPos, Rgb, Rng, Vec3, TICKS_PER_SECOND};
use haiku_mobs::{Burst, BurstKind};
use haiku_world::World;

use crate::glow_batch::GlowBatch;
use crate::glow_shapes::{across, light_of, push_disc, push_streak};
use crate::textured_batch::TexturedBatch;
use crate::textured_items::{block_face_tiles, light_at};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The most bursts that a frame draws, the youngest first (APPROX,
/// docs/dragon_design.md, 10.4).
const MAX_BURSTS: usize = 24;

/// The most stones that a frame draws (APPROX, docs/dragon_design.md, 10.4).
const MAX_STONES: u32 = 1_200;

/// How many stones have to burst after a burst before its own go sooner than
/// they would, and at how many the last of them is gone. So the wreck, which
/// bursts twice in every five ticks, stays under `MAX_STONES` by itself, and
/// what has to go shrinks and does not vanish (APPROX, R646).
const CROWD: (f64, f64) = (400.0, 1_400.0);

/// The ticks in which the stones of a new burst come to count for the older
/// ones (APPROX, R646).
const COUNTS_IN: f64 = 5.0;

/// What pulls a stone down in a tick where nothing makes it lighter, in
/// blocks a tick (docs/dragon_design.md, 10.4).
const GRAVITY: f64 = 0.08;

/// The share of its speed that a stone keeps in a tick
/// (docs/dragon_design.md, 10.4).
const DRAG: f64 = 0.98;

/// The pieces of a block. How many, how fast and for how long is that of the
/// table of the design (10.4); the weights of all four are our own (APPROX,
/// R646).
const RUBBLE: Stones = Stones {
  count: 160,
  size: (0.15, 0.5),
  speed: (0.3, 1.1),
  rises: RISES,
  life: 60.0,
  weight: 1.0,
};

/// Clouds of dust. They have no weight, or they would lie a hundred blocks
/// down when they are gone.
const DUST: Stones = Stones {
  count: 40,
  size: (1.5, 4.0),
  speed: (0.05, 0.3),
  rises: RISES,
  life: 80.0,
  weight: 0.0,
};

/// Glowing sparks. Hot as they are they sink slowly.
const EMBERS: Stones = Stones {
  count: 60,
  size: (0.15, 0.4),
  speed: (0.4, 1.6),
  rises: RISES,
  life: 50.0,
  weight: 0.25,
};

/// Splinters of glass. Their size is our own (APPROX, R646).
const SHARDS: Stones = Stones {
  count: 80,
  size: (0.12, 0.35),
  speed: (0.2, 0.9),
  rises: RISES,
  life: 50.0,
  weight: 1.0,
};

/// Sparks of a great blast, nearly level and faster than anything else: the
/// fastest are ahead of its ring for 7 ticks, and then it runs through them
/// (`BURST_SPEED` of haiku_game). Their size is half the width of a streak
/// (APPROX, R703).
const SPARKS: Stones = Stones {
  count: 140,
  size: (0.06, 0.12),
  speed: (1.0, 7.5),
  rises: (-0.1, 0.45),
  life: 26.0,
  weight: 0.25,
};

/// The colour of dust (docs/dragon_design.md, 10.4).
const DUST_RGB: Rgb = Rgb::from_hex(0x3A_34_40);

/// How strong one cloud of dust is. Forty of them lie on each other at the
/// beginning, and dust shall not flash (APPROX, R646).
const DUST_LIGHT: f64 = 0.12;

/// The ticks in which a cloud of dust comes up (APPROX, R646).
const DUST_COMES: f64 = 10.0;

/// How large a cloud of dust is when it begins and when it is gone, beside
/// its size (APPROX, R646).
const DUST_GROWS: (f64, f64) = (0.6, 1.5);

/// The colours between which each ember has its own (docs/dragon_design.md,
/// 10.4).
const EMBER_RGB: (Rgb, Rgb) =
  (Rgb::from_hex(0xFF_60_D0), Rgb::from_hex(0xFF_B0_40));

/// The least reach of an ember as a share of its distance, so that it is
/// seen from afar (APPROX, R646).
const LEAST_SPARK: f64 = 0.003;

/// The colour of a splinter (docs/dragon_design.md, 10.4).
const SHARD_RGB: Rgb = Rgb::from_hex(0xE0_A0_FF);

/// The share of its light that a splinter has when it is seen from its edge
/// (APPROX, R646).
const SHARD_EDGE: f64 = 0.25;

/// The colours between which each spark has its own (APPROX, R703).
const SPARK_RGB: (Rgb, Rgb) =
  (Rgb::from_hex(0xFF_F2_FF), Rgb::from_hex(0xFF_9A_E8));

/// Half the least width of a spark as a share of its distance, so that it is
/// seen from afar, and the share of its life in which it goes dark (APPROX,
/// R703).
const SPARK_SEEN: (f64, f64) = (0.002, 0.4);

/// The share of its life in which a stone gets small and goes (APPROX,
/// R646).
const GOES: f64 = 0.25;

/// The share of the life of its burst that a stone has at least, so that
/// they do not all go at once (APPROX, R646).
const SHORT_LIFE: f64 = 0.6;

/// The most turns of a stone in a second (APPROX, R646).
const TURNS: f64 = 1.5;

/// The least and the most of its speed with which a stone goes up; below 0
/// it goes down (APPROX, R646). Sparks have their own.
const RISES: (f64, f64) = (-0.15, 1.0);

/// The shade of the top, of the sides and of the bottom of a stone (L6014,
/// in one figure for the sides).
const SHADES: (f64, f64, f64) = (1.0, 0.7, 0.5);

/// The tint of a stone: none.
const NO_TINT: [f32; 3] = [1.0; 3];

/// The three ways of a stone that has not turned.
const WAYS: [Vec3; 3] = [
  Vec3::new(1.0, 0.0, 0.0),
  Vec3::new(0.0, 1.0, 0.0),
  Vec3::new(0.0, 0.0, 1.0),
];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// How the stones of one kind of burst fly.
#[derive(Clone, Copy, Debug)]
struct Stones {
  /// How many there are.
  count: u32,
  /// The least and the greatest size in blocks: the edge of a stone, and the
  /// reach of a round light.
  size: (f64, f64),
  /// The least and the greatest speed at the beginning, in blocks a tick.
  speed: (f64, f64),
  /// The least and the most of it that goes up; below 0 it goes down.
  rises: (f64, f64),
  /// The ticks until the last one is gone.
  life: f64,
  /// The share of the gravity that pulls it down.
  weight: f64,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// Records the stones of `bursts` as an eye at `eye` sees them, in the
/// coordinates of the land, which is `world`: the pieces of a block in the
/// first of `batches`, all that glows in the second.
///
/// The youngest `MAX_BURSTS` are drawn, and no more than `MAX_STONES`
/// stones. Where much bursts, the older stones go sooner (`crowded`), so
/// that the picture seldom comes to that cut, at which stones vanish.
pub(crate) fn push_bursts(
  batches: (&mut TexturedBatch, &mut GlowBatch),
  bursts: &[Burst],
  eye: Vec3,
  world: &World,
) {
  let (textured, glow) = batches;
  let blocks = &world.content().blocks;
  let pull = world.dimension.pull(GRAVITY);
  let mut room = MAX_STONES;
  for (burst, crowd) in crowded(bursts) {
    let stones = stones_of(burst.kind);
    let lit = lit_at(burst.at, world);
    let age = f64::from(burst.age);
    for number in 0..stones.count {
      let mut rng = chance_of(burst, number);
      let Some(stone) = flight(&stones, burst, pull, crowd, &mut rng) else {
        continue;
      };
      if room == 0 {
        return;
      }
      room -= 1;
      match burst.kind {
        BurstKind::Rubble(state) => {
          let tiles = block_face_tiles(blocks.block_of(state));
          let ways = turned(age, &mut rng);
          push_piece(textured, stone, ways, (tiles, lit), eye, &mut rng);
        }
        BurstKind::Dust => push_dust(glow, stone, age, eye),
        BurstKind::Embers => push_ember(glow, stone, eye, &mut rng),
        BurstKind::Shards => {
          push_shard(glow, stone, turned(age, &mut rng), eye);
        }
        BurstKind::Sparks => {
          // Where it was a tick ago, by the same chance.
          let earlier = Burst {
            age: (burst.age - 1.0).max(0.0),
            ..*burst
          };
          let mut same = chance_of(burst, number);
          let was = flight(&stones, &earlier, pull, crowd, &mut same);
          if let Some((from, _, _)) = was {
            push_spark(glow, stone, from, eye, &mut rng);
          }
        }
      }
    }
  }
}

/// The youngest `MAX_BURSTS` of `bursts` whose time is not over, the
/// youngest first, each with the share of a life by which its stones go
/// sooner because of all that has burst after it (`CROWD`).
///
/// A burst comes to count for the older ones little by little, and counts
/// less and less at its end. So no stone vanishes when another burst begins,
/// and none comes back when one is over.
fn crowded(bursts: &[Burst]) -> Vec<(&Burst, f64)> {
  let flies = |burst: &&Burst| {
    let life = stones_of(burst.kind).life;
    (0.0..life).contains(&f64::from(burst.age))
  };
  let mut young: Vec<&Burst> = bursts.iter().filter(flies).collect();
  young.sort_by(|a, b| a.age.total_cmp(&b.age));
  young.truncate(MAX_BURSTS);
  let (begins, gone) = CROWD;
  // The stones of all that has burst after the one at hand.
  let mut after = 0.0_f64;
  let mut out = Vec::with_capacity(young.len());
  for burst in young {
    out.push((burst, ((after - begins) / (gone - begins)).max(0.0)));
    let stones = stones_of(burst.kind);
    let age = f64::from(burst.age);
    let goes = (1.0 - age / stones.life) / GOES;
    let counts = (age / COUNTS_IN).min(goes).min(1.0);
    after += f64::from(stones.count) * counts;
  }
  out
}

/// The numbers by which the stone `number` of `burst` flies.
fn chance_of(burst: &Burst, number: u32) -> Rng {
  Rng::new(mix64(burst.seed).wrapping_add(u64::from(number)))
}

/// How the stones of the kind `kind` fly.
fn stones_of(kind: BurstKind) -> Stones {
  match kind {
    BurstKind::Rubble(_) => RUBBLE,
    BurstKind::Dust => DUST,
    BurstKind::Embers => EMBERS,
    BurstKind::Shards => SHARDS,
    BurstKind::Sparks => SPARKS,
  }
}

/// The value at the share `share` of the way through `range`.
fn within(range: (f64, f64), share: f64) -> f64 {
  range.0 + (range.1 - range.0) * share
}

/// Where a stone of `burst` is now, how large it is, and what share of its
/// life is over, all by the numbers that `rng` gives it. `None` for one that
/// is gone. `pull` is the gravity of the land in blocks a tick, and `crowd`
/// the share of its life by which it goes sooner (`crowded`).
fn flight(
  stones: &Stones,
  burst: &Burst,
  pull: f64,
  crowd: f64,
  rng: &mut Rng,
) -> Option<(Vec3, f64, f64)> {
  let ahead = way_in(stones.rises, rng);
  let thrown = ahead * within(stones.speed, rng.next_f64());
  let size = within(stones.size, rng.next_f64());
  let life = stones.life * within((SHORT_LIFE, 1.0), rng.next_f64());
  let age = f64::from(burst.age);
  let over = age / life + crowd;
  if over >= 1.0 {
    return None;
  }
  let at = burst.at + flown(thrown, pull * stones.weight, age);
  Some((at, size, over))
}

/// A direction by the numbers of `rng`, 1 long, whose height lies in
/// `rises`. All of these are as likely as each other.
fn way_in(rises: (f64, f64), rng: &mut Rng) -> Vec3 {
  let (sin, cos) = (rng.next_f64() * TAU).sin_cos();
  let up = within(rises, rng.next_f64());
  let level = (1.0 - up * up).max(0.0).sqrt();
  Vec3::new(cos * level, up, sin * level)
}

/// How far a stone has come after `ticks` ticks that was thrown with the
/// speed `thrown`: in each tick it is pulled down by `pull` blocks a tick,
/// goes on, and then keeps `DRAG` of its speed. This is the sum of all of
/// them, and between two ticks it goes on evenly enough.
fn flown(thrown: Vec3, pull: f64, ticks: f64) -> Vec3 {
  let kept = (1.0 - DRAG.powf(ticks)) / (1.0 - DRAG);
  let down = pull * (ticks - DRAG * kept) / (1.0 - DRAG);
  thrown * kept - Vec3::new(0.0, down, 0.0)
}

/// The three ways of a stone that tumbles, after `age` ticks: about an axis
/// and as fast as `rng` has it.
fn turned(age: f64, rng: &mut Rng) -> [Vec3; 3] {
  let axis = way_in((-1.0, 1.0), rng);
  let each = TURNS / f64::from(TICKS_PER_SECOND) * rng.next_f64();
  let (sin, cos) = ((rng.next_f64() + each * age) * TAU).sin_cos();
  WAYS.map(|way| {
    let along = axis * (axis.dot(way) * (1.0 - cos));
    way * cos + axis.cross(way) * sin + along
  })
}

/// The size of a stone of which the share `over` of its life is over: it
/// keeps its size, and at the end it shrinks to nothing.
fn shrunk(size: f64, over: f64) -> f64 {
  size * ((1.0 - over) / GOES).min(1.0)
}

/// Records a piece of a block: a small block with a part of the picture of
/// the large one on each side, of which the three sides are drawn that the
/// eye can see. `stone` is that of `flight` and `ways` those of `turned`;
/// `look` holds the tiles of the block and the light (block, sky).
fn push_piece(
  batch: &mut TexturedBatch,
  stone: (Vec3, f64, f64),
  ways: [Vec3; 3],
  look: ([u32; 6], (f32, f32)),
  eye: Vec3,
  rng: &mut Rng,
) {
  let (at, size, over) = stone;
  let (tiles, light) = look;
  let half = shrunk(size, over) * 0.5;
  // The part of the picture is as large as the piece itself.
  let (left, top) =
    (rng.next_f64() * (1.0 - size), rng.next_f64() * (1.0 - size));
  let (right, low) = ((left + size) as f32, (top + size) as f32);
  let (left, top) = (left as f32, top as f32);
  let uv = [[left, low], [right, low], [right, top], [left, top]];
  // The side of the block on the first and the last way, its top on the
  // second: the order of the tiles is up, down, north, south, west, east.
  let shown = [tiles[4], tiles[0], tiles[4]];
  for (k, way) in ways.into_iter().enumerate() {
    let away = (at - eye).dot(way) > 0.0;
    let out = if away { -way } else { way };
    let (u, v) = (ways[(k + 1) % 3] * half, ways[(k + 2) % 3] * half);
    let middle = at + out * half;
    let corners =
      [middle - u - v, middle + u - v, middle + u + v, middle - u + v];
    let shade = shade_of(out.y);
    batch.push_quad_uv(corners, uv, shown[k], light, shade, NO_TINT);
  }
}

/// The shade of a side that looks up by `up`, from 1 for a top to -1 for a
/// bottom.
fn shade_of(up: f64) -> f32 {
  let (top, side, bottom) = SHADES;
  let toward = if up > 0.0 { top } else { bottom };
  within((side, toward), up.abs().min(1.0)) as f32
}

/// Records a cloud of dust, `age` ticks after its burst.
fn push_dust(
  glow: &mut GlowBatch,
  stone: (Vec3, f64, f64),
  age: f64,
  eye: Vec3,
) {
  let (at, size, over) = stone;
  let offset = at - eye;
  let away = offset.length();
  let reach = size * within(DUST_GROWS, over);
  // One that the eye stands in is not seen, or it would come and go with a
  // step.
  let near = (away / reach).min(1.0);
  let strength = DUST_LIGHT * (age / DUST_COMES).min(1.0) * (1.0 - over);
  if near * strength <= 0.0 {
    return;
  }
  let light = light_of(DUST_RGB, (near * strength) as f32);
  let (side, up) = across(offset);
  push_disc(glow, at, (side * reach, up * reach), light, true);
}

/// Records a glowing spark, in a colour of its own.
fn push_ember(
  glow: &mut GlowBatch,
  stone: (Vec3, f64, f64),
  eye: Vec3,
  rng: &mut Rng,
) {
  let (at, size, over) = stone;
  let offset = at - eye;
  let away = offset.length();
  let reach = shrunk(size.max(LEAST_SPARK * away), over);
  if away <= reach {
    return;
  }
  let rgb = EMBER_RGB.0.lerp(EMBER_RGB.1, rng.next_f32());
  let light = light_of(rgb, (1.0 - over) as f32);
  let (side, up) = across(offset);
  push_disc(glow, at, (side * reach, up * reach), light, false);
}

/// Records a splinter of glass: a triangle that gleams when it is seen from
/// its flat side.
fn push_shard(
  glow: &mut GlowBatch,
  stone: (Vec3, f64, f64),
  ways: [Vec3; 3],
  eye: Vec3,
) {
  let (at, size, over) = stone;
  let offset = at - eye;
  let away = offset.length();
  let size = shrunk(size, over);
  if away <= size {
    return;
  }
  let facing = (offset.dot(ways[2]) / away).abs();
  let gleam = within((SHARD_EDGE, 1.0), facing) * (1.0 - over);
  let light = light_of(SHARD_RGB, gleam as f32);
  let (long, wide) = (ways[0] * size, ways[1] * size);
  let corners = [
    at + long,
    at - long * 0.5 + wide * 0.4,
    at - long * 0.5 - wide * 0.4,
  ];
  glow.push(corners, [light; 3]);
}

/// Records a spark: a streak from `from`, where it was a tick ago, in a
/// colour of its own.
fn push_spark(
  glow: &mut GlowBatch,
  stone: (Vec3, f64, f64),
  from: Vec3,
  eye: Vec3,
  rng: &mut Rng,
) {
  let (at, size, over) = stone;
  let (least, fades) = SPARK_SEEN;
  let half = size.max(least * (at - eye).length());
  let (white, pink) = SPARK_RGB;
  let rgb = white.lerp(pink, rng.next_f64() as f32);
  let strength = ((1.0 - over) / fades).min(1.0) as f32;
  push_streak(glow, (from, at), half, light_of(rgb, strength), eye);
}

/// The light at the place of a burst: the brighter of its cell and of the
/// one two layers up, since many burst at the ground.
fn lit_at(at: Vec3, world: &World) -> (f32, f32) {
  let cell = BlockPos::containing(at);
  let here = light_at(world, cell);
  let over = light_at(world, cell.add(0, 2, 0));
  (here.0.max(over.0), here.1.max(over.1))
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  use std::collections::HashMap;

  use haiku_content::{BlockKind, Content, RockKind};
  use haiku_core::DimensionType;

  /// The End without a chunk.
  fn the_end() -> World {
    World::new_in(DimensionType::END, 1, Rng::new(1), Content::get())
  }

  /// A burst of the kind `kind` at (8, 200, 8), `age` ticks old.
  fn burst(kind: BurstKind, age: f32, seed: u64) -> Burst {
    Burst {
      at: Vec3::new(8.0, 200.0, 8.0),
      kind,
      age,
      seed,
    }
  }

  /// What `bursts` leave for an eye 40 blocks away.
  fn drawn(bursts: &[Burst]) -> (TexturedBatch, GlowBatch) {
    let (mut textured, mut glow) = (TexturedBatch::new(), GlowBatch::new());
    let eye = Vec3::new(8.0, 201.6, -32.0);
    push_bursts((&mut textured, &mut glow), bursts, eye, &the_end());
    (textured, glow)
  }

  /// Pieces of End Stone.
  fn rubble() -> BurstKind {
    let kind = BlockKind::Rock(RockKind::EndStone);
    BurstKind::Rubble(Content::get().blocks.default_state(kind))
  }

  #[test]
  fn r646_the_formula_is_the_flight_tick_by_tick() {
    let thrown = Vec3::new(0.7, 1.1, -0.3);
    for pull in [0.0, 0.016, 0.064, 0.08] {
      let (mut at, mut speed) = (Vec3::ZERO, thrown);
      assert_eq!(flown(thrown, pull, 0.0), Vec3::ZERO);
      for tick in 1..=80 {
        speed = speed - Vec3::new(0.0, pull, 0.0);
        at = at + speed;
        speed = speed * DRAG;
        let formula = flown(thrown, pull, f64::from(tick));
        assert!((formula - at).length() < 1e-9, "{pull}, {tick}");
      }
    }
    // Dust would be far under the ground if it had a weight.
    assert!(flown(Vec3::ZERO, 0.064, 80.0).y < -100.0);
  }

  #[test]
  fn r646_a_burst_follows_from_its_seed_and_its_age_alone() {
    for kind in [
      rubble(),
      BurstKind::Dust,
      BurstKind::Embers,
      BurstKind::Shards,
      BurstKind::Sparks,
    ] {
      let first = drawn(&[burst(kind, 12.5, 7)]);
      let again = drawn(&[burst(kind, 12.5, 7)]);
      assert_eq!(first.0, again.0, "{kind:?}");
      assert_eq!(first.1.triangles(), again.1.triangles(), "{kind:?}");
      let other = drawn(&[burst(kind, 12.5, 8)]);
      let same = other.0 == first.0
        && other.1.triangles() == first.1.triangles();
      assert!(!same, "{kind:?}: another seed flies otherwise");
      // No stone has gone at this age, and all are gone at the end.
      let stones = stones_of(kind);
      let each = match kind {
        BurstKind::Rubble(_) => 6,
        BurstKind::Dust => 12,
        BurstKind::Embers => 6,
        BurstKind::Shards => 1,
        BurstKind::Sparks => 8,
      };
      let count = first.0.triangles().len() + first.1.triangles().len();
      assert_eq!(count as u32, stones.count * each, "{kind:?}");
      for age in [stones.life as f32, -0.5, 1e6] {
        let (textured, glow) = drawn(&[burst(kind, age, 7)]);
        let none = textured.triangles().is_empty() && glow.is_empty();
        assert!(none, "{kind:?} at {age}");
      }
    }
  }

  #[test]
  fn r703_sparks_fly_far_and_nearly_level_and_are_gone_in_26_ticks() {
    let far = |age: f32| -> (f64, f64) {
      let (_, glow) = drawn(&[burst(BurstKind::Sparks, age, 3)]);
      let mut most = (0.0_f64, 0.0_f64);
      // The second corner of the first triangle of each is its bright end.
      for streak in glow.triangles().chunks(8) {
        let out = streak[0].corners[1] - Vec3::new(8.0, 200.0, 8.0);
        most.0 = most.0.max(out.horizontal_length());
        most.1 = most.1.max(out.y.abs());
      }
      most
    };
    let (out, up) = far(4.0);
    // The ring is 28 blocks out by then (`BURST_SPEED` of haiku_game).
    assert!((22.0..29.2).contains(&out), "{out}");
    assert!(up < 0.6 * out, "{up} up");
    let (out, _) = far(15.0);
    assert!((75.0..98.1).contains(&out), "{out}: the ring is at 105");
    let (_, glow) = drawn(&[burst(BurstKind::Sparks, 26.0, 3)]);
    assert!(glow.is_empty());
    // In the tick of the blast itself none has moved.
    let (_, glow) = drawn(&[burst(BurstKind::Sparks, 0.0, 3)]);
    assert!(glow.is_empty());
  }

  #[test]
  fn r646_a_frame_draws_1200_stones_of_24_bursts_at_most() {
    // Eight bursts of rubble are 1,280 stones.
    let many: Vec<Burst> =
      (0..8).map(|k| burst(rubble(), 5.0, k)).collect();
    assert_eq!(drawn(&many).0.triangles().len(), 1_200 * 6);
    // Of thirty bursts of dust the oldest six are left out.
    let dust = |ages: std::ops::Range<u32>| -> Vec<Burst> {
      ages.map(|k| burst(BurstKind::Dust, k as f32, u64::from(k))).collect()
    };
    let all = drawn(&dust(1..31)).1;
    let young = drawn(&dust(1..25)).1;
    assert_eq!(all.triangles(), young.triangles());
    assert_eq!(all.triangles().len(), 24 * 40 * 12);
  }

  /// The stones of the wreck `ticks` ticks after it, by the seed of their
  /// burst and their number: how much of its size each of them has, and the
  /// age of its burst. Three bursts begin it, and then come two in every
  /// five ticks until 60 (docs/dragon_design.md, 10.6).
  fn wreck_at(ticks: f32) -> HashMap<(u64, u32), (f64, f32)> {
    let begun = [BurstKind::Embers, rubble(), BurstKind::Shards];
    let mut all = begun.map(|kind| (0_u8, kind)).to_vec();
    for born in (4_u8..60).step_by(5) {
      all.extend([(born, rubble()), (born, BurstKind::Dust)]);
    }
    let bursts: Vec<Burst> = all
      .into_iter()
      .zip(0_u64..)
      .map(|((born, kind), k)| burst(kind, ticks - f32::from(born), k))
      .collect();
    let mut out = HashMap::new();
    for (burst, crowd) in crowded(&bursts) {
      let stones = stones_of(burst.kind);
      for number in 0..stones.count {
        let mut rng = chance_of(burst, number);
        let stone = flight(&stones, burst, 0.064, crowd, &mut rng);
        if let Some((_, _, over)) = stone {
          let left = shrunk(1.0, over);
          out.insert((burst.seed, number), (left, burst.age));
        }
      }
    }
    out
  }

  #[test]
  fn r646_the_stones_of_the_wreck_shrink_and_none_vanishes() {
    let mut before = wreck_at(0.0);
    assert_eq!(before.len(), 300);
    for half in 1..=280_u16 {
      let ticks = f32::from(half) * 0.5;
      let now = wreck_at(ticks);
      // No stone falls to the cut, which would take it in full size.
      assert!(now.len() <= 1_200, "{} at {ticks}", now.len());
      for (stone, (left, age)) in &now {
        let was = before.get(stone).map_or(0.0, |(was, _)| *was);
        if *age > 0.0 {
          assert!((was - left).abs() < 0.16, "{stone:?} at {ticks}");
        } else {
          assert_eq!(*left, 1.0, "a new burst has all of its stones");
        }
      }
      let gone = before.iter().filter(|(at, _)| !now.contains_key(*at));
      for (stone, (was, _)) in gone {
        assert!(*was < 0.16, "{stone:?} vanishes at {ticks}: {was}");
      }
      before = now;
    }
    assert!(before.is_empty());
  }

  #[test]
  fn r646_the_pieces_of_a_block_are_small_blocks_with_its_picture() {
    let (textured, _) = drawn(&[burst(rubble(), 10.0, 3)]);
    let block = {
      let kind = BlockKind::Rock(RockKind::EndStone);
      Content::get().blocks.id(kind)
    };
    let tiles = block_face_tiles(block);
    let eye = Vec3::new(8.0, 201.6, -32.0);
    for two in textured.triangles().chunks(2) {
      let [a, b, c] = two[0].corners;
      let (long, wide) = ((b - a).length(), (c - b).length());
      assert!((long - wide).abs() < 1e-9 && (b - a).dot(c - b).abs() < 1e-9);
      assert!((0.149..=0.501).contains(&long), "{long}");
      assert!(tiles.contains(&two[0].tile));
      let part = two[0].uv[1][0] - two[0].uv[0][0];
      assert!((f64::from(part) - long).abs() < 1e-6, "{part} and {long}");
      assert!(two[0].uv.iter().flatten().all(|v| (0.0..=1.0).contains(v)));
      assert!((0.5..=1.0).contains(&two[0].shade));
      let far = (a - eye).length();
      assert!((20.0..60.0).contains(&far), "{far}");
    }
    assert_eq!((shade_of(1.0), shade_of(-1.0)), (1.0, 0.5));
    assert_eq!(shade_of(0.0), 0.7);
  }

  #[test]
  fn r646_dust_comes_up_slowly_and_nothing_glows_at_its_end() {
    // The light that all corners of the kind have together.
    let light = |kind: BurstKind, age: f32| -> f32 {
      let (_, glow) = drawn(&[burst(kind, age, 11)]);
      let lights = glow.triangles().iter().flat_map(|one| one.light);
      lights.flatten().sum()
    };
    let dust = |age: f32| light(BurstKind::Dust, age);
    assert_eq!(dust(0.0), 0.0, "no flash");
    assert!(dust(2.0) < dust(8.0) * 0.5);
    assert!(dust(78.0) < dust(12.0) * 0.02);
    for kind in [BurstKind::Embers, BurstKind::Shards] {
      assert!(light(kind, 49.0) < light(kind, 1.0) * 0.02, "{kind:?}");
    }
  }
}
