//! The souls that rise from a sculk catalyst in its bloom (the second
//! playtest report of 28 December 2026, issue 5; R679).
//!
//! There is no particle system. As with the ritual of the pedestals, each
//! soul is a small bright cube of the flat batch, and where it is follows
//! from the bloom, its own number and its age, so nothing is stored between
//! frames.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::f64::consts::TAU;

use haiku_core::{Rgb, Rng, Vec3};
use haiku_world::{SculkBloom, World};

use crate::flat_batch::FlatBatch;
use crate::light_stream::push_glow_cube;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The souls of one bloom (APPROX, R679: the report says only "with soul
/// particles").
const SOULS: u32 = 12;

/// The ticks for which one soul is seen; they begin one after the other in
/// what is left of the bloom (APPROX, R679).
const LIFE: f64 = 22.0;

/// The side of a soul when it begins, in blocks. It gets smaller until it is
/// gone (APPROX, R679).
const SIDE: f64 = 0.16;

/// How high a soul rises over the catalyst, in blocks (APPROX, R679).
const RISE: f64 = 1.1;

/// How far a soul sways to each side as it rises, in blocks (APPROX, R679).
const SWAY: f64 = 0.12;

/// The colours between which each soul has its own (own art, R679).
const SOUL_RGB: (Rgb, Rgb) =
  (Rgb::from_hex(0x1F_B8_C4), Rgb::from_hex(0xB8_FF_F2));

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// Records the souls of all blooms of `world` at `partial` of the way to the
/// next tick, in the coordinates of the land.
pub(crate) fn push_souls(
  batch: &mut FlatBatch,
  world: &World,
  partial: f32,
) {
  for bloom in world.blooms() {
    let age = bloom.age(world.game_time) as f64 + f64::from(partial);
    for number in 0..SOULS {
      if let Some((middle, side, colour)) = soul_of(bloom, number, age) {
        push_glow_cube(batch, middle, side, colour);
      }
    }
  }
}

/// The middle, the side and the colour of the soul `number` of `bloom`,
/// `age` ticks after that began, or `None` before it begins and when it is
/// gone.
fn soul_of(
  bloom: &SculkBloom,
  number: u32,
  age: f64,
) -> Option<(Vec3, f64, Rgb)> {
  let at = bloom.at;
  let mut rng = Rng::for_block(bloom.since as i64, u64::from(number), at);
  let begins = rng.next_f64() * (SculkBloom::TICKS as f64 - LIFE);
  let over = (age - begins) / LIFE;
  if !(0.0..1.0).contains(&over) {
    return None;
  }
  let foot = Vec3::new(
    f64::from(at.x) + rng.next_f64(),
    f64::from(at.y) + 1.0,
    f64::from(at.z) + rng.next_f64(),
  );
  let (sin, cos) = ((rng.next_f64() + over) * TAU).sin_cos();
  let way = Vec3::new(cos * SWAY, over * RISE, sin * SWAY);
  let colour = SOUL_RGB.0.lerp(SOUL_RGB.1, rng.next_f32());
  Some((foot + way, SIDE * (1.0 - over), colour))
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  use haiku_content::{BlockKind, Content};
  use haiku_core::{BlockPos, ChunkPos, DimensionHeights};
  use haiku_world::{Chunk, SetBlockFlags};

  /// The cell of the catalyst.
  const AT: BlockPos = BlockPos::new(5, 70, 9);

  /// A world whose catalyst blooms since `ago` ticks.
  fn blooming(ago: u64) -> World {
    let c = Content::get();
    let mut world = World::new(1, Rng::new(1), c);
    let chunk = Chunk::new(ChunkPos::new(0, 0), DimensionHeights::OVERWORLD);
    world.insert_chunk(chunk);
    let catalyst = c.blocks.default_state(BlockKind::SculkCatalyst);
    world
      .set_block(AT, catalyst, SetBlockFlags::RAW)
      .expect("the chunk is loaded");
    world.feed_catalyst(AT, AT.center(), 0);
    world.game_time += ago;
    world
  }

  #[test]
  fn r679_souls_rise_over_the_catalyst_and_are_gone_at_the_end() {
    for ago in 0..SculkBloom::TICKS {
      let mut batch = FlatBatch::new();
      push_souls(&mut batch, &blooming(ago), 0.5);
      let found = batch.triangles();
      assert!(found.len() <= SOULS as usize * 12);
      if (8..=20).contains(&ago) {
        assert_eq!(found.len(), SOULS as usize * 12, "all of them: {ago}");
      }
      for corner in found.iter().flat_map(|t| t.corners) {
        let off = corner - AT.center();
        assert!(off.x.abs() < 0.8 && off.z.abs() < 0.8, "{off:?}");
        assert!((0.3..=1.8).contains(&off.y), "{off:?}");
      }
    }
    let mut batch = FlatBatch::new();
    push_souls(&mut batch, &blooming(SculkBloom::TICKS), 0.0);
    assert!(batch.triangles().is_empty(), "the last one is gone");
  }

  #[test]
  fn r679_a_world_without_a_bloom_has_no_souls() {
    let mut batch = FlatBatch::new();
    let world = World::new(1, Rng::new(1), Content::get());
    push_souls(&mut batch, &world, 0.0);
    assert!(batch.triangles().is_empty());
  }
}
