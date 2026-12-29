//! Tests of the gates before the challenge rooms in the picture (R696).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{BlockKind, BlockStateId, PropertyKey, RockKind};
use haiku_core::{
  tally_cells, DimensionType, Direction, Rng, TallyLight, TallyMove,
  TallySight,
};
use haiku_items::BlockEntities;
use haiku_player::{GameMode, Player};
use haiku_world::{Chunk, ChunkStatus, SetBlockFlags};

use super::*;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The middle cell of the lowest row of the gate. Its wall lies across z,
/// and the arena is behind it, to the south.
const FOOT: BlockPos = BlockPos::new(8, 70, 10);

/// The render distance of the frames, in chunks, and the chunks that are
/// loaded round the gate: one more, for the borders of the meshes.
const RADIUS: u32 = 2;
const RING: i32 = 3;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A wall with a gate in it, and a player before it.
struct Hall {
  /// The land.
  world: World,
  /// The player, whose eye sees the frames.
  player: Player,
  /// The creatures, of which there are none.
  entities: EntityStore,
  /// What the chests hold, which is nothing.
  blocks: BlockEntities,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Hall {
  /// The hall with the player `away` blocks before the middle of the wall.
  fn new(away: f64) -> Hall {
    let content = Content::get();
    let blocks = &content.blocks;
    let mut world =
      World::new_in(DimensionType::END, 1, Rng::new(1), content);
    let heights = world.dimension.heights;
    let around = ChunkRect::around(ChunkPos::new(0, 0), RING);
    for pos in around.positions() {
      let mut chunk = Chunk::new(pos, heights);
      chunk.status = ChunkStatus::Full;
      world.insert_chunk(chunk);
    }
    let bricks = BlockKind::Rock(RockKind::StoneBricks);
    let stone = blocks.default_state(bricks);
    let mut put = |at: BlockPos, state: BlockStateId| {
      world
        .set_block(at, state, SetBlockFlags::RAW)
        .expect("the cell is loaded");
    };
    for x in 0..16 {
      for z in 0..16 {
        put(BlockPos::new(x, 69, z), stone);
      }
      for y in 70..78 {
        put(BlockPos::new(x, y, FOOT.z), stone);
      }
    }
    // The blocks of the gate. Nobody sees them.
    let gate = blocks.default_state(BlockKind::TallyGate);
    let south = Direction::HORIZONTAL
      .iter()
      .position(|&side| side == Direction::South)
      .expect("it is one of the four");
    let gate =
      blocks.with_value(gate, PropertyKey::HorizontalFacing, south as u8);
    let cells = tally_cells(FOOT, Direction::South);
    for (cell, at) in (0_u8..).zip(cells) {
      put(at, blocks.with_value(gate, PropertyKey::TallyCell, cell));
    }
    for pos in world.chunk_positions() {
      world.finish_chunk(pos);
    }
    let feet = Vec3::new(8.5, 70.0, 10.5 - away);
    let mut player = Player::new(feet, GameMode::Survival, content);
    // Along z, towards the gate.
    (player.body.yaw, player.body.prev_yaw) = (0.0, 0.0);
    (player.body.pitch, player.body.prev_pitch) = (0.0, 0.0);
    Hall {
      world,
      player,
      entities: EntityStore::new(content),
      blocks: BlockEntities::new(),
    }
  }

  /// The picture that `r` draws when the session lists `tallies`, once every
  /// mesh is there.
  fn picture(&self, r: &mut Renderer, tallies: &[TallySight]) -> Vec<u32> {
    let scene = Scene {
      world: &self.world,
      player: &self.player,
      entities: &self.entities,
      block_entities: &self.blocks,
      partial_tick: 0.0,
      look: None,
      target: None,
      show_hitboxes: false,
      show_chunk_borders: false,
      hide_hand: true,
      seconds: 0.0,
      portal: 0.0,
      ships: &[],
      gates: &[],
      tallies,
      eye_drift: Drift::NONE,
      veil: None,
      sight: None,
    };
    for _ in 0..400 {
      r.draw_world(&scene);
      r.compose();
      if r.terrain_built() {
        return r.framebuffer().color.clone();
      }
      std::thread::sleep(std::time::Duration::from_millis(10));
    }
    panic!("the terrain was never built");
  }
}

/// Gate `level` in the wall, `tick` ticks into `moves`.
fn sight(
  level: u8,
  moves: TallyMove,
  tick: f32,
  light: TallyLight,
) -> TallySight {
  TallySight {
    foot: FOOT,
    arena: Direction::South,
    level,
    moves,
    ticks: (tick, tick),
    light,
    whole: true,
  }
}

/// A renderer on the CPU path with frames of 96 by 72 pixels, and no fade,
/// so that the first frame with every mesh is the last one.
fn cpu() -> Renderer {
  let settings = RenderSettings {
    render_scale: 1,
    render_distance: RADIUS,
    chunk_fade_seconds: 0.0,
    ..RenderSettings::default()
  };
  Renderer::new(Content::get(), settings, 96, 72)
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[test]
fn r696_a_gate_is_in_the_picture_when_the_session_lists_it() {
  let hall = Hall::new(5.0);
  let mut r = cpu();
  let empty = hall.picture(&mut r, &[]);
  assert!(r.textured.triangles().is_empty(), "its blocks show nothing");
  let mut before = vec![empty];
  // What the eye sees of gate 3 in its middle is the middle sword.
  let middle = 36 * 96 + 48;
  let bright = |picture: &[u32]| {
    [16, 8, 0].map(|by| (picture[middle] >> by) & 0xFF).iter().sum::<u32>()
  };
  let shut = TallyMove::Shut;
  let asleep =
    hall.picture(&mut r, &[sight(3, shut, 0.0, TallyLight::Rest)]);
  let awake =
    hall.picture(&mut r, &[sight(3, shut, 0.0, TallyLight::Awake)]);
  assert!(bright(&awake) > bright(&asleep), "it takes light");
  assert!(!r.glow.is_empty(), "and gives some");
  before.push(asleep);
  before.push(awake);
  for (moves, tick, light) in [
    (TallyMove::Opening, 3.0, TallyLight::Awake),
    (TallyMove::Opening, 9.0, TallyLight::Awake),
    (TallyMove::Open, 0.0, TallyLight::Awake),
    (TallyMove::Barred, 0.0, TallyLight::Wave),
  ] {
    let picture = hall.picture(&mut r, &[sight(3, moves, tick, light)]);
    assert!(!before.contains(&picture), "{moves:?} at {tick}");
    before.push(picture);
  }
}

#[test]
#[ignore = "needs a GPU; run with --ignored"]
fn r696_the_gpu_draws_the_gates_as_the_cpu_does() -> Result<(), GpuError> {
  // So near that no pixel covers more than a texel: farther away the GPU
  // takes a smaller sheet, which the CPU does not have (R582).
  let hall = Hall::new(1.6);
  let mut slow = cpu();
  let mut fast = cpu();
  fast.use_gpu()?;
  for level in 1..=5 {
    for (moves, tick, light) in [
      (TallyMove::Shut, 0.0, TallyLight::Count { lit: 0, ticks: 2.0 }),
      (TallyMove::Shut, 0.0, TallyLight::Awake),
      (TallyMove::Opening, 7.0, TallyLight::Awake),
      (TallyMove::Barred, 0.0, TallyLight::Wave),
    ] {
      let sights = [sight(level, moves, tick, light)];
      let one = hall.picture(&mut slow, &sights);
      let other = hall.picture(&mut fast, &sights);
      let apart = |(a, b): (&u32, &u32)| {
        [16, 8, 0].into_iter().any(|shift| {
          ((a >> shift) & 0xFF).abs_diff((b >> shift) & 0xFF) > 3
        })
      };
      let wrong =
        one.iter().zip(&other).filter(|&pair| apart(pair)).count();
      // APPROX: at the edge of a texel the two paths may round apart.
      assert!(
        wrong * 10 <= one.len(),
        "{wrong} pixels of gate {level}, {moves:?} at {tick}"
      );
    }
  }
  Ok(())
}
