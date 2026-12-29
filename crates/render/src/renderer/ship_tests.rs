//! Tests of the End ships in the picture: the layers of a frame, their
//! shift, the light of the End, and the veil (R603).
//!
//! A ship is a few blocks here, a raft, in the docks of a world of air. It
//! is moored over the chunk (0, 0) of the land.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{BlockKind, DyeColor, PropertyKey, RockKind};
use haiku_core::{
  gate_cells, Axis, DimensionType, GateSight, Rng, ShipSight, DOCKS_SHIFT,
};
use haiku_items::{BlockEntities, CompassTarget};
use haiku_mobs::{DragonPose, EndSight};
use haiku_player::{GameMode, Player, SleepState};
use haiku_world::{Chunk, ChunkStatus, SetBlockFlags};

use super::*;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// How far the docks of a ship moored over the land lie, in chunks.
const DOCK: i32 = DOCKS_SHIFT / CHUNK_WIDTH;

/// How far the docks lie, in blocks.
const FAR: f64 = DOCKS_SHIFT as f64;

/// The chunks round a home that a test loads: the render distance of its
/// frames, and one more for the borders of the meshes.
const RING: i32 = 3;

/// The render distance of the frames, in chunks. The chunks beside that of
/// the eye are drawn block by block at it.
const RADIUS: u32 = 2;

/// Where the player stands in most frames.
const FEET: Vec3 = Vec3::new(8.5, 71.0, 8.5);

/// The middle cell of the gate of `gate_rig`.
const GATE: BlockPos = BlockPos::new(DOCKS_SHIFT + 8, 71, 10);

/// Stone, the block that a raft is mostly made of.
const STONE: BlockKind = BlockKind::Rock(RockKind::Stone);

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// What the frames of a test show.
struct Rig {
  /// The land and the docks.
  world: World,
  /// The player, whose eye sees the frames.
  player: Player,
  /// The creatures.
  entities: EntityStore,
  /// What the chests hold, which is nothing.
  blocks: BlockEntities,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Rig {
  /// The End with nothing in it, and the chunks round each of `homes`
  /// loaded and dark.
  fn new(homes: &[(i32, i32)]) -> Rig {
    Rig::in_dimension(DimensionType::END, homes)
  }

  /// As `new`, in the dimension `dimension`.
  fn in_dimension(dimension: DimensionType, homes: &[(i32, i32)]) -> Rig {
    let content = Content::get();
    let mut rig = Rig {
      world: World::new_in(dimension, 1, Rng::new(1), content),
      player: Player::new(FEET, GameMode::Survival, content),
      entities: EntityStore::new(content),
      blocks: BlockEntities::new(),
    };
    for &home in homes {
      rig.load(home);
    }
    rig
  }

  /// The land and the docks of one raft, all lit.
  fn with_docks(build: impl Fn(&mut Rig)) -> Rig {
    let mut rig = Rig::new(&[(0, 0), (DOCK, 0)]);
    build(&mut rig);
    rig.light();
    rig
  }

  /// Loads the chunks round `home`, empty and dark.
  fn load(&mut self, home: (i32, i32)) {
    let heights = self.world.dimension.heights;
    let around = ChunkRect::around(ChunkPos::new(home.0, home.1), RING);
    for pos in around.positions() {
      if self.world.chunk(pos).is_none() {
        let mut chunk = Chunk::new(pos, heights);
        chunk.status = ChunkStatus::Full;
        self.world.insert_chunk(chunk);
      }
    }
  }

  /// Lights every loaded chunk.
  fn light(&mut self) {
    for pos in self.world.chunk_positions() {
      self.world.finish_chunk(pos);
    }
  }

  /// Puts the default state of `kind` at (`x`, `y`, `z`).
  fn put(&mut self, x: i32, y: i32, z: i32, kind: BlockKind) {
    let state = self.world.content().blocks.default_state(kind);
    self
      .world
      .set_block(BlockPos::new(x, y, z), state, SetBlockFlags::RAW)
      .expect("the cell is loaded");
  }

  /// Sets the player's feet at `feet`, looking along `look`, the yaw and
  /// the pitch, at the last tick and at this one.
  fn stand(&mut self, feet: Vec3, look: (f32, f32)) {
    let body = &mut self.player.body;
    (body.pos, body.prev_pos) = (feet, feet);
    (body.yaw, body.prev_yaw) = (look.0, look.0);
    (body.pitch, body.prev_pitch) = (look.1, look.1);
  }

  /// Adds a zombie with its feet at `feet`, the same one every time.
  fn zombie(&mut self, feet: Vec3) {
    let content = Content::get();
    let mut mob =
      haiku_mobs::Mob::new(MobKind::Zombie, content, &mut Rng::new(3));
    mob.clear_equipment();
    let def = content.mob(MobKind::Zombie);
    let params = haiku_mobs::Mob::body_params(def, mob.is_baby());
    self.entities.spawn(
      EntityKind::Mob(mob),
      haiku_player::Body::new(feet, params),
      haiku_mobs::SpawnReason::Command,
    );
  }

  /// The scene of a frame that sees the ships `ships`, for an eye in the
  /// space with the drift `eye`.
  fn scene<'a>(&'a self, ships: &'a [ShipSight], eye: Drift) -> Scene<'a> {
    Scene {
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
      ships,
      gates: &[],
      tallies: &[],
      eye_drift: eye,
      veil: None,
      sight: None,
    }
  }

  /// The picture that `r` draws of `scene` with these arguments once
  /// every mesh is there.
  fn picture(
    &self,
    r: &mut Renderer,
    ships: &[ShipSight],
    eye: Drift,
  ) -> Vec<u32> {
    settled(r, &self.scene(ships, eye))
  }
}

/// The picture that `r` draws of `scene` once every mesh is there.
fn settled(r: &mut Renderer, scene: &Scene<'_>) -> Vec<u32> {
  for _ in 0..400 {
    r.draw_world(scene);
    r.compose();
    if r.terrain_built() {
      return r.framebuffer().color.clone();
    }
    std::thread::sleep(std::time::Duration::from_millis(10));
  }
  panic!("the terrain was never built");
}

/// The settings of the frames: no fade, so that the first frame with every
/// mesh is the last one.
fn settings() -> RenderSettings {
  RenderSettings {
    render_scale: 1,
    render_distance: RADIUS,
    chunk_fade_seconds: 0.0,
    ..RenderSettings::default()
  }
}

/// A renderer on the CPU path with frames of 96 by 72 pixels.
fn cpu() -> Renderer {
  Renderer::new(Content::get(), settings(), 96, 72)
}

/// The raft whose docks are the two chunks from (`DOCK`, `z`) on, seen
/// where `drift` puts it.
fn sight_at(z: i32, drift: Drift) -> ShipSight {
  ShipSight {
    id: ChunkPos::new(0, z),
    chunks: ChunkRect {
      lo: ChunkPos::new(DOCK, z),
      hi: ChunkPos::new(DOCK, z + 1),
    },
    drift,
  }
}

/// The raft at its pier.
fn moored() -> ShipSight {
  sight_at(0, Drift::MOORED)
}

/// Builds a raft with its corner at x `x`, with glass on it and a post.
fn build_raft(rig: &mut Rig, x: i32) {
  for dx in 6..=11 {
    for z in 10..=13 {
      rig.put(x + dx, 69, z, STONE);
    }
  }
  for y in 70..=72 {
    let glass = BlockKind::StainedGlass(DyeColor::Red);
    rig.put(x + 9, y, 11, glass);
    rig.put(x + 10, y, 13, BlockKind::Dirt);
  }
}

/// Builds a tower on the land, beside the raft.
fn build_tower(rig: &mut Rig) {
  for y in 66..=74 {
    rig.put(4, y, 14, BlockKind::Dirt);
  }
}

/// A drift between two ticks, a little way from the pier. Its parts are
/// sums of a few powers of two, so an `f64` holds every place exactly.
fn under_way() -> Drift {
  let prev = Drift::MOORED.now + Vec3::new(0.5, 0.25, 0.25);
  Drift {
    prev,
    now: prev + Vec3::new(1.5, 0.125, 0.5),
  }
}

/// The three pictures that `r` makes of the raft at its pier: as land, as a
/// ship seen from the land, and as a ship seen from her deck.
fn moored_pictures(r: &mut Renderer) -> [Vec<u32>; 3] {
  let look = (0.0, 15.0);
  let mut land = Rig::with_docks(|rig| {
    build_raft(rig, 0);
    build_tower(rig);
  });
  land.stand(FEET, look);
  let as_land = land.picture(r, &[], Drift::NONE);
  r.begin_world();
  let mut rig = Rig::with_docks(|rig| {
    build_raft(rig, DOCKS_SHIFT);
    build_tower(rig);
  });
  rig.stand(FEET, look);
  let ashore = rig.picture(r, &[moored()], Drift::NONE);
  rig.stand(FEET + Vec3::new(FAR, 0.0, 0.0), look);
  let aboard = rig.picture(r, &[moored()], Drift::MOORED);
  r.begin_world();
  [as_land, ashore, aboard]
}

/// The pictures that `r` makes of the raft under way, `part` of the way
/// between two ticks: from the land, and from the same place in the
/// coordinates of the deck.
fn passing_pictures(r: &mut Renderer, part: f32) -> [Vec<u32>; 2] {
  let drift = under_way();
  let ships = [sight_at(0, drift)];
  let mut rig = Rig::with_docks(|rig| {
    build_raft(rig, DOCKS_SHIFT);
    build_tower(rig);
  });
  rig.stand(FEET, (0.0, 15.0));
  let mut scene = rig.scene(&ships, Drift::NONE);
  scene.partial_tick = part;
  let ashore = settled(r, &scene);
  // He hangs still in the land, so the deck moves away under him.
  rig.player.body.prev_pos = FEET - drift.prev;
  rig.player.body.pos = FEET - drift.now;
  let mut scene = rig.scene(&ships, drift);
  scene.partial_tick = part;
  let aboard = settled(r, &scene);
  r.begin_world();
  [ashore, aboard]
}

/// Draws 60 frames with `r` of a floor of the land and of a raft with
/// another floor at the same place, from changing places in the land and
/// aboard, and holds each against that of the land alone by `alone`.
fn hold_the_shared_rows(r: &mut Renderer, alone: &mut Renderer) {
  let mut rig = Rig::with_docks(|rig| {
    for x in 3..=12 {
      for z in 3..=12 {
        rig.put(x, 69, z, BlockKind::Dirt);
        rig.put(DOCKS_SHIFT + x, 69, z, STONE);
      }
    }
  });
  let ships = [moored()];
  let mut rng = Rng::new(603);
  for frame in 0..60 {
    let feet = Vec3::new(
      rng.next_f64() * 12.0 + 2.0,
      rng.next_f64() * 5.0 + 70.0,
      rng.next_f64() * 12.0 + 2.0,
    );
    let look = (rng.next_f32() * 360.0, rng.next_f32() * 60.0 + 25.0);
    for (eye, by) in [(Drift::NONE, 0.0), (Drift::MOORED, FAR)] {
      rig.stand(feet + Vec3::new(by, 0.0, 0.0), look);
      let both = rig.picture(r, &ships, eye);
      let land = rig.picture(alone, &[], eye);
      assert!(both == land, "frame {frame}: the raft shows through");
    }
  }
  let drawn = &r.visible.sections;
  assert!(drawn.iter().any(|section| section.layer == 1), "it is drawn");
}

/// Lit docks with a wall across them and an awake gate in it that runs along
/// x, and a player in the dark land before it.
fn gate_rig() -> Rig {
  let mut rig = Rig::new(&[(0, 0), (DOCK, 0)]);
  for x in 3..=13 {
    for y in 69..=75 {
      rig.put(DOCKS_SHIFT + x, y, 10, STONE);
    }
  }
  let blocks = &Content::get().blocks;
  let gate = blocks.default_state(BlockKind::WingGate);
  let awake = blocks.with_value(gate, PropertyKey::Lit, 1);
  for (cell, at) in (0..9).zip(gate_cells(GATE, Axis::X)) {
    let state = blocks.with_value(awake, PropertyKey::GateCell, cell);
    rig
      .world
      .set_block(at, state, SetBlockFlags::RAW)
      .expect("the cell is loaded");
  }
  for pos in rig.world.chunk_positions() {
    if pos.x > DOCK / 2 {
      rig.world.finish_chunk(pos);
    }
  }
  rig.stand(Vec3::new(8.5, 70.0, 4.5), (0.0, 0.0));
  rig
}

/// What `r` draws of the gate of `rig`, whose leaves are `way` of their way,
/// on a ship with the drift `drift`.
fn gate_picture(
  r: &mut Renderer,
  rig: &Rig,
  drift: Drift,
  way: f32,
) -> Vec<u32> {
  let ships = [sight_at(0, drift)];
  let gates = [GateSight {
    at: GATE,
    way: (way, way),
    light: None,
  }];
  let mut scene = rig.scene(&ships, Drift::NONE);
  scene.gates = &gates;
  settled(r, &scene)
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[test]
fn r603_a_raft_at_its_pier_gives_the_picture_of_the_same_raft_as_land() {
  let mut r = cpu();
  let [as_land, ashore, aboard] = moored_pictures(&mut r);
  assert!(ashore == as_land, "seen from the land");
  assert!(aboard == as_land, "seen from the deck");
  // Without the ship the raft is missing, and with it nothing else is.
  let mut rig = Rig::with_docks(|rig| {
    build_raft(rig, DOCKS_SHIFT);
    build_tower(rig);
  });
  rig.stand(FEET, (0.0, 15.0));
  let bare = rig.picture(&mut r, &[], Drift::NONE);
  assert!(bare != as_land, "the raft is in view");
  r.begin_world();
  let mut empty = Rig::with_docks(build_tower);
  empty.stand(FEET, (0.0, 15.0));
  let without = empty.picture(&mut r, &[moored()], Drift::NONE);
  assert!(without == bare, "a ship without a block changes no pixel");
}

#[test]
fn r603_the_eye_ashore_and_the_eye_aboard_see_the_same_between_two_ticks() {
  let mut r = cpu();
  let mut seen = Vec::new();
  for part in [0.0, 0.25, 0.5, 1.0] {
    let [ashore, aboard] = passing_pictures(&mut r, part);
    assert!(ashore == aboard, "{part} of the way");
    assert!(!seen.contains(&ashore), "the raft moves between the ticks");
    seen.push(ashore);
  }
}

#[test]
fn r603_a_new_drift_starts_no_mesh_job() {
  let mut rig = Rig::with_docks(|rig| {
    build_raft(rig, DOCKS_SHIFT);
    build_tower(rig);
  });
  rig.stand(FEET, (0.0, 15.0));
  let mut r = cpu();
  let first = rig.picture(&mut r, &[moored()], Drift::NONE);
  let held = r.draw_world(&rig.scene(&[moored()], Drift::NONE)).counts;
  // Over 40 ticks she goes 20 blocks, so the eye comes to another chunk of
  // her docks, and as much up as she may.
  let mut drift = Drift::MOORED;
  for tick in 0..40 {
    drift = drift.step(drift.now + Vec3::new(0.5, 0.125, 0.0));
    let ships = [sight_at(0, drift)];
    let mut scene = rig.scene(&ships, Drift::NONE);
    scene.partial_tick = 0.5;
    let timing = r.draw_world(&scene);
    assert_eq!(timing.meshes_built, 0, "tick {tick}");
    assert_eq!(r.workers.in_flight(), 0, "tick {tick}");
    assert_eq!(timing.counts.meshes_held, held.meshes_held);
    assert!(r.terrain_built(), "tick {tick}");
  }
  r.compose();
  assert!(r.framebuffer().color != first, "she has gone somewhere");
}

#[test]
fn r603_glass_is_blended_by_where_it_is_seen_in_whatever_layer_it_is() {
  let wall = |rig: &mut Rig, x: i32, z: i32, colour: DyeColor| {
    for dx in 6..=10 {
      for y in 70..=75 {
        rig.put(x + dx, y, z, BlockKind::StainedGlass(colour));
      }
    }
  };
  // A red pane at z 11 and a blue one behind it, in the next section.
  let (near, far) = ((11, DyeColor::Red), (17, DyeColor::Blue));
  let mut r = cpu();
  let mut picture = |panes: &[(i32, (i32, DyeColor))]| {
    let mut rig = Rig::with_docks(|rig| {
      for &(x, (z, colour)) in panes {
        wall(rig, x, z, colour);
      }
    });
    rig.stand(FEET, (0.0, 0.0));
    r.begin_world();
    rig.picture(&mut r, &[moored()], Drift::NONE)
  };
  let land = picture(&[(0, near), (0, far)]);
  assert!(picture(&[(DOCKS_SHIFT, near), (0, far)]) == land, "a near raft");
  assert!(picture(&[(0, near), (DOCKS_SHIFT, far)]) == land, "a far raft");
  // Both are seen, and the order counts.
  assert!(picture(&[(0, near)]) != land, "the far one shows through");
  assert!(picture(&[(0, far)]) != land, "the near one is seen");
  let swapped = [(0, (11, DyeColor::Blue)), (0, (17, DyeColor::Red))];
  assert!(picture(&swapped) != land, "blue over red is not red over blue");
}

#[test]
#[ignore = "needs a GPU; run with --ignored"]
fn r684_the_gpu_draws_glass_as_the_cpu_does() -> Result<(), GpuError> {
  // Red glass, water and blue glass, one behind the other.
  let mut rig = Rig::with_docks(|rig| {
    for x in 5..=11 {
      for y in 70..=75 {
        rig.put(x, y, 11, BlockKind::StainedGlass(DyeColor::Red));
        rig.put(x, y, 12, BlockKind::Water);
        rig.put(x, y, 13, BlockKind::StainedGlass(DyeColor::Blue));
      }
    }
  });
  let mut slow = cpu();
  let mut fast = cpu();
  fast.use_gpu()?;
  let mut last: Vec<u32> = Vec::new();
  for (z, yaw) in [(10.0, 0.0), (15.0, 180.0)] {
    rig.stand(Vec3::new(8.4, 71.0, z), (yaw, 5.0));
    let one = rig.picture(&mut slow, &[], Drift::NONE);
    let other = rig.picture(&mut fast, &[], Drift::NONE);
    let apart = |(a, b): (&u32, &u32)| {
      [16, 8, 0].into_iter().any(|shift| {
        ((a >> shift) & 0xFF).abs_diff((b >> shift) & 0xFF) > 3
      })
    };
    let wrong = one.iter().zip(&other).filter(|&pair| apart(pair)).count();
    // APPROX: the GPU takes a smaller sheet for the streaks of the glass
    // farther away (R582). Another order would change every pixel.
    assert!(wrong * 4 <= one.len(), "{wrong} pixels from z {z}");
    assert!(other != last, "red is before blue, or blue before red");
    last = other;
  }
  Ok(())
}

#[test]
fn r603_the_rows_that_exist_twice_always_show_the_same_side() {
  hold_the_shared_rows(&mut cpu(), &mut cpu());
}

#[test]
fn r603_creatures_go_with_their_layer_and_take_the_light_of_their_cells() {
  // The first ship lies in the dark. The second one has her docks 80
  // blocks further south, straight ahead of a camera aboard the first.
  let mut rig = Rig::new(&[(0, 0), (DOCK, 0), (DOCK, 5)]);
  for pos in rig.world.chunk_positions() {
    if pos.x < DOCK / 2 || pos.z > 3 {
      rig.world.finish_chunk(pos);
    }
  }
  let first = moored();
  let second = Drift::resting(BlockPos::new(3, 0, -80));
  let ships = [first, sight_at(5, second)];
  // Where the three are seen from the land: ashore, and on either deck.
  let seen = [
    Vec3::new(5.5, 70.0, 6.0),
    Vec3::new(8.5, 70.0, 7.0),
    Vec3::new(11.5, 70.0, 8.0),
  ];
  rig.zombie(seen[0]);
  rig.zombie(seen[1] - first.drift.now);
  rig.zombie(seen[2] - second.now);
  let feet = Vec3::new(8.5, 71.0, 0.5);
  let wide = RenderSettings {
    render_distance: 12,
    ..settings()
  };
  let mut r = Renderer::new(Content::get(), wide, 96, 72);
  let mut frames = Vec::new();
  for (eye, by) in [(Drift::NONE, 0.0), (Drift::MOORED, FAR)] {
    let from = Vec3::new(by, 0.0, 0.0);
    rig.stand(feet + from, (0.0, 0.0));
    let mut scene = rig.scene(&ships, eye);
    scene.show_hitboxes = true;
    r.draw_world(&scene);
    assert_eq!(r.stats().entities_drawn, 3, "each one is drawn once");
    let triangles = r.world_batch.triangles();
    assert_eq!(triangles.len(), 3 * 72);
    for (body, at) in triangles.chunks(72).zip(seen) {
      let near = |p: Vec3| (p - from - at).length() < 3.0;
      assert!(body.iter().all(|tri| tri.corners.into_iter().all(near)));
    }
    let brightest = |body: usize| {
      triangles[72 * body..72 * (body + 1)]
        .iter()
        .map(|tri| tri.colour.r.max(tri.colour.g).max(tri.colour.b))
        .max()
        .expect("a zombie has triangles")
    };
    assert_eq!(brightest(0), brightest(2), "both stand in the open");
    let dark = u32::from(brightest(1));
    assert!(2 * dark < u32::from(brightest(0)), "the first deck is dark");
    // The boxes of the three and of the player go with them.
    let lines = r.overlay_batch.lines();
    assert!(lines.len() >= 4 * 12);
    let eye_near = |p: Vec3| (p - feet - from).length() < 12.0;
    assert!(lines.iter().all(|line| eye_near(line.a) && eye_near(line.b)));
    let corners: Vec<Vec3> = triangles
      .iter()
      .flat_map(|tri| tri.corners.map(|p| p - from))
      .collect();
    frames.push(corners);
  }
  // Nothing on the screen moves as the eye changes over.
  let pairs = frames[0].iter().zip(&frames[1]);
  for (a, b) in pairs {
    assert!((*a - *b).length() < 1e-6, "{a:?} is {b:?} from the deck");
  }
}

#[test]
fn r603_the_lid_of_a_chest_on_a_deck_goes_with_her() {
  // The land is dark and the docks are lit.
  let mut rig = Rig::new(&[(0, 0), (DOCK, 0)]);
  rig.put(DOCKS_SHIFT + 8, 70, 8, BlockKind::Chest);
  for pos in rig.world.chunk_positions() {
    if pos.x > DOCK / 2 {
      rig.world.finish_chunk(pos);
    }
  }
  let drift = Drift::MOORED.now + Vec3::new(0.5, 2.0, 0.25);
  let still = Drift {
    prev: drift,
    now: drift,
  };
  rig.stand(Vec3::new(8.5, 73.0, 3.5), (0.0, 20.0));
  let mut r = cpu();
  rig.picture(&mut r, &[sight_at(0, still)], Drift::NONE);
  let lid = r.textured.triangles();
  assert_eq!(lid.len(), 12, "one lid");
  let corners = lid.iter().flat_map(|tri| tri.corners);
  for p in corners {
    assert!((8.5..=9.5).contains(&p.x), "{p:?}");
    assert!((72.0..=73.5).contains(&p.y), "{p:?}");
    assert!((8.25..=9.25).contains(&p.z), "{p:?}");
  }
  assert!(lid.iter().all(|tri| tri.sky_light > 0.0), "lit by her cells");
}

#[test]
fn r632_a_gate_on_a_deck_goes_with_her() {
  let rig = gate_rig();
  let mut r = cpu();
  let still = |by: Vec3| {
    let now = Drift::MOORED.now + by;
    Drift { prev: now, now }
  };
  let mut places = Vec::new();
  for by in [Vec3::ZERO, Vec3::new(0.5, 0.25, 1.75)] {
    gate_picture(&mut r, &rig, still(by), 0.5);
    let tris = r.textured.triangles();
    assert!(!tris.is_empty(), "the gate is in the frame");
    // It is seen where the drift puts her, the same as before.
    let moved: Vec<Vec3> = tris
      .iter()
      .flat_map(|tri| tri.corners)
      .map(|corner| corner - by)
      .collect();
    let low = moved.iter().map(|p| p.x).fold(f64::INFINITY, f64::min);
    let high = moved.iter().map(|p| p.x).fold(0.0, f64::max);
    assert!((low + high - 17.0).abs() < 1e-6, "{low} to {high}");
    assert!((6.0..=7.0).contains(&low), "{low}");
    places.push(moved);
    // The land is dark, and the metal has the light of the docks.
    assert!(tris.iter().all(|tri| tri.sky_light > 0.0));
  }
  let pairs = places[0].iter().zip(&places[1]);
  for (a, b) in pairs {
    assert!((*a - *b).length() < 1e-6, "{a:?} and {b:?}");
  }
}

#[test]
fn r632_a_gate_opens_in_the_picture_and_its_lines_shine() {
  let rig = gate_rig();
  let mut r = cpu();
  let mut before: Vec<Vec<u32>> = Vec::new();
  for way in [0.0, 0.25, 0.5, 0.75, 1.0] {
    let picture = gate_picture(&mut r, &rig, Drift::MOORED, way);
    assert!(!before.contains(&picture), "it goes on at {way}");
    before.push(picture);
  }
  // The heart of the shut gate is before the eye, and it is bright.
  let sum = |colour: u32| {
    [16, 8, 0].map(|by| (colour >> by) & 0xFF).iter().sum::<u32>()
  };
  let middle = 36 * 96 + 48;
  let near = [middle - 96, middle, middle + 96];
  assert!(near.iter().any(|&at| sum(before[0][at]) > 450));
}

#[test]
#[ignore = "needs a GPU; run with --ignored"]
fn r632_the_gpu_draws_a_gate_as_the_cpu_does() -> Result<(), GpuError> {
  // So near that no pixel covers more than a texel: farther away the GPU
  // takes a smaller sheet, which the CPU does not have (R582).
  let mut rig = gate_rig();
  rig.stand(Vec3::new(8.5, 70.0, 8.9), (0.0, 0.0));
  let mut slow = cpu();
  let mut fast = cpu();
  fast.use_gpu()?;
  for way in [0.0, 0.4, 1.0] {
    let one = gate_picture(&mut slow, &rig, Drift::MOORED, way);
    let other = gate_picture(&mut fast, &rig, Drift::MOORED, way);
    let apart = |(a, b): (&u32, &u32)| {
      [16, 8, 0].into_iter().any(|shift| {
        ((a >> shift) & 0xFF).abs_diff((b >> shift) & 0xFF) > 3
      })
    };
    let wrong = one.iter().zip(&other).filter(|&pair| apart(pair)).count();
    // APPROX: at the edge of a texel the two paths may round apart.
    assert!(wrong * 10 <= one.len(), "{wrong} pixels at {way}");
  }
  Ok(())
}

#[test]
fn r603_a_new_world_forgets_the_ship_of_the_last_one() {
  // The rafts of both worlds have the same id and the same cells, so only
  // their blocks differ.
  let world_of = |kind: BlockKind| {
    let mut rig = Rig::with_docks(|rig| {
      for x in 6..=10 {
        rig.put(DOCKS_SHIFT + x, 71, 12, kind);
      }
    });
    rig.stand(FEET, (0.0, 0.0));
    rig
  };
  let (old, new) = (world_of(STONE), world_of(BlockKind::Dirt));
  let ships = [moored()];
  let fresh = new.picture(&mut cpu(), &ships, Drift::NONE);
  let mut r = cpu();
  assert!(old.picture(&mut r, &ships, Drift::NONE) != fresh);
  r.begin_world();
  assert!(!r.terrain_built());
  assert!(r.ships.is_empty());
  assert!(new.picture(&mut r, &ships, Drift::NONE) == fresh, "built anew");
  // And while the meshes of the old one are still being made.
  let mut r = cpu();
  r.draw_world(&old.scene(&ships, Drift::NONE));
  r.begin_world();
  assert!(new.picture(&mut r, &ships, Drift::NONE) == fresh, "in flight");
}

#[test]
fn r603_the_terrain_is_built_when_the_docks_are_too() {
  let mut rig = Rig::new(&[(0, 0)]);
  rig.stand(FEET, (0.0, 15.0));
  let mut r = cpu();
  for _ in 0..5 {
    r.draw_world(&rig.scene(&[moored()], Drift::NONE));
  }
  assert!(!r.terrain_built(), "her docks are not loaded");
  assert!(r.terrain_progress() < 1.0);
  r.draw_world(&rig.scene(&[], Drift::NONE));
  assert!(r.terrain_built(), "the land alone is");
  rig.load((DOCK, 0));
  build_raft(&mut rig, DOCKS_SHIFT);
  rig.picture(&mut r, &[moored()], Drift::NONE);
  assert_eq!(r.terrain_progress(), 1.0);
  assert!(r.ships[0].grid.held() > 0);
  // Her docks unload.
  for z in 0..=1 {
    r.forget_chunk(ChunkPos::new(DOCK, z));
  }
  assert_eq!(r.ships[0].grid.held(), 0);
}

#[test]
fn r603_the_end_has_no_day_and_is_dark_under_a_roof() {
  // A floor under the feet, seen from straight above, at noon and at
  // midnight, under the open sky and in cells that no light reaches.
  let middle = |dimension: DimensionType, ticks: u64, open: bool| {
    let mut rig = Rig::in_dimension(dimension, &[(0, 0)]);
    for x in 4..=12 {
      for z in 4..=12 {
        rig.put(x, 69, z, STONE);
      }
    }
    if open {
      rig.light();
    }
    rig.world.clock.set(ticks);
    rig.stand(FEET, (0.0, 90.0));
    rig.picture(&mut cpu(), &[], Drift::NONE)
  };
  let end = DimensionType::END;
  let open = middle(end.clone(), 6_000, true);
  assert!(open == middle(end.clone(), 18_000, true), "it has no day");
  let roofed = middle(end, 6_000, false);
  let mean = |picture: &[u32]| -> u64 {
    let sum: u64 = picture.iter().map(|&c| u64::from(c & 0xFF)).sum();
    sum / picture.len() as u64
  };
  assert!(mean(&roofed) > 4, "not black: {}", mean(&roofed));
  assert!(mean(&open) > 2 * mean(&roofed), "{}", mean(&open));
  // The Overworld keeps its day.
  let home = DimensionType::OVERWORLD;
  let noon = middle(home.clone(), 6_000, true);
  assert!(noon != middle(home, 18_000, true));
}

#[test]
fn r603_the_veil_takes_the_place_of_the_tint_of_waking() {
  let mut rig = Rig::new(&[(0, 0)]);
  rig.player.sleep = SleepState::Waking { ticks: 0 };
  let mut r = cpu();
  let mut effects = |veil: Option<(Rgb, f32)>| {
    let mut scene = rig.scene(&[], Drift::NONE);
    scene.veil = veil;
    r.draw_world(&scene);
    r.effects.clone()
  };
  assert!(effects(None).tints(), "he wakes in the dark");
  let clear = effects(Some((BLACK, 0.0)));
  assert!(!clear.tints(), "a clear veil hides the tint");
  let half = effects(Some((BLACK, 0.5)));
  assert_eq!(half.tinted(0x80_40_FF), 0x40_20_80);
  let white = Rgb::from_hex(0xFF_FF_FF);
  assert_eq!(effects(Some((white, 1.0))).tinted(0x12_34_56), 0xFF_FF_FF);
}

#[test]
fn r640_a_sight_with_nothing_in_it_changes_no_pixel() {
  let mut rig = Rig::with_docks(|rig| build_raft(rig, DOCKS_SHIFT));
  rig.stand(FEET, (0.0, 15.0));
  let ships = [moored()];
  let nothing = EndSight::default();
  let mut r = cpu();
  let [without, with] = [None, Some(&nothing)].map(|sight| {
    let mut scene = rig.scene(&ships, Drift::NONE);
    scene.sight = sight;
    settled(&mut r, &scene)
  });
  assert!(without == with, "the End as it is without the dragon");
}

#[test]
fn r603_a_compass_held_aboard_points_from_where_he_is_seen() {
  let content = Content::get();
  let mut rig = Rig::new(&[(0, 0), (DOCK, 0)]);
  let target = CompassTarget {
    door: BlockPos::new(500, 70, 8),
    dimension: haiku_core::DimensionId::End,
  };
  let kind = ItemKind::EnderCompass;
  let plain = ItemStack::of(kind, 1, content);
  let compass = plain.with_compass(target, content);
  *rig.player.inventory.hand_mut(Hand::Main) = Some(compass);
  let mut r = cpu();
  let mut tiles = Vec::new();
  for (eye, by) in [(Drift::NONE, 0.0), (Drift::MOORED, FAR)] {
    rig.stand(FEET + Vec3::new(by, 0.0, 0.0), (0.0, 0.0));
    let mut scene = rig.scene(&[], eye);
    scene.hide_hand = false;
    r.draw_world(&scene);
    let held = r.hand_textured.triangles();
    tiles.push(held.first().expect("the compass is held").tile);
  }
  // The door is to the east, a quarter turn to the left of the south. From
  // the docks themselves it would lie to the west.
  assert_eq!(tiles[0], r.atlas.compass_tile(8).index() as u32);
  assert_eq!(tiles[1], tiles[0]);
}

#[test]
#[ignore = "needs a GPU; run with --ignored"]
fn r603_the_gpu_draws_the_ships_as_the_cpu_does() -> Result<(), GpuError> {
  let near = |a: &[u32], b: &[u32]| {
    let apart = |(&a, &b): (&u32, &u32)| {
      [16, 8, 0].into_iter().any(|shift| {
        ((a >> shift) & 0xFF).abs_diff((b >> shift) & 0xFF) > 3
      })
    };
    let wrong = a.iter().zip(b).filter(|&pair| apart(pair)).count();
    // APPROX: at the edge of a texel the two paths may round apart.
    assert!(wrong * 20 <= a.len(), "{wrong} of {} pixels", a.len());
  };
  let mut gpu = cpu();
  gpu.use_gpu()?;
  let [as_land, ashore, aboard] = moored_pictures(&mut gpu);
  assert!(ashore == as_land, "seen from the land");
  assert!(aboard == as_land, "seen from the deck");
  near(&as_land, &moored_pictures(&mut cpu())[0]);
  for part in [0.0, 0.25, 0.5, 1.0] {
    let [ashore, aboard] = passing_pictures(&mut gpu, part);
    assert!(ashore == aboard, "{part} of the way");
    near(&ashore, &passing_pictures(&mut cpu(), part)[0]);
  }
  let mut alone = cpu();
  alone.use_gpu()?;
  hold_the_shared_rows(&mut gpu, &mut alone);
  // Meshes that were made for the CPU go to the GPU with their layer.
  let mut rig = Rig::with_docks(|rig| build_raft(rig, DOCKS_SHIFT));
  rig.stand(FEET, (0.0, 15.0));
  let mut late = cpu();
  let drawn = rig.picture(&mut late, &[moored()], Drift::NONE);
  late.use_gpu()?;
  near(&rig.picture(&mut late, &[moored()], Drift::NONE), &drawn);
  Ok(())
}

/// She before one who stands in the End at `FEET`, coming toward him from
/// the south in the pose `pose` (R649).
fn coming(pose: DragonPose) -> EndSight {
  EndSight {
    dragon: Some(DragonPose {
      heart: FEET + Vec3::new(2.5, 3.8, 45.0),
      ahead: Vec3::new(0.0, 0.0, -1.0),
      shine: 1.0,
      ..pose
    }),
    ..EndSight::default()
  }
}

#[test]
fn r649_without_a_gpu_she_is_there_and_moves_with_the_land() {
  let mut rig = Rig::new(&[(0, 0)]);
  rig.light();
  rig.stand(FEET, (0.0, 0.0));
  let mut r = cpu();
  let nobody = settled(&mut r, &rig.scene(&[], Drift::NONE));
  let sight = coming(DragonPose::DIVE);
  let mut scene = rig.scene(&[], Drift::NONE);
  scene.sight = Some(&sight);
  let shown = settled(&mut r, &scene);
  let hers = shown.iter().zip(&nobody).filter(|(a, b)| a != b).count();
  assert!(hers * 50 > nobody.len(), "{hers} pixels of her");
  // Her heart shines in the open breast.
  let rose = |colour: &&u32| {
    let part = |shift: u32| (**colour >> shift) & 0xFF;
    part(16) > 0xA0 && part(8) < part(0)
  };
  assert!(shown.iter().filter(rose).count() > 3, "the heart is lit");
}

#[test]
#[ignore = "needs a GPU; run with --ignored"]
fn r649_both_ways_show_her_at_the_same_place() -> Result<(), GpuError> {
  let mut rig = Rig::new(&[(0, 0)]);
  rig.light();
  rig.stand(FEET, (0.0, 0.0));
  let content = Content::get();
  let mut by_cpu = Renderer::new(content, settings(), 320, 240);
  let mut by_gpu = Renderer::new(content, settings(), 320, 240);
  by_gpu.use_gpu()?;
  let bare = rig.scene(&[], Drift::NONE);
  let nobody = [&mut by_cpu, &mut by_gpu].map(|r| settled(r, &bare));
  // The two pictures of her are not the same, for the GPU works out scales
  // and lights for each pixel. The outline is.
  let mut night = DragonPose::GLIDE;
  night.anger = 1.0;
  for (pose, same) in [(DragonPose::GLIDE, 90), (night, 60)] {
    let sight = coming(pose);
    let mut scene = rig.scene(&[], Drift::NONE);
    scene.sight = Some(&sight);
    let [cpu, gpu] = [(&mut by_cpu, 0), (&mut by_gpu, 1)].map(|(r, way)| {
      let shown = settled(r, &scene);
      let pairs = shown.iter().zip(&nobody[way]);
      pairs.map(|(a, b)| a != b).collect::<Vec<bool>>()
    });
    let hers = cpu.iter().filter(|there| **there).count();
    let both = cpu.iter().zip(&gpu).filter(|(a, b)| **a && **b).count();
    assert!(hers > 1_000, "{hers} pixels of her");
    // APPROX: in phase two her wings are curtains that end elsewhere.
    assert!(both * 100 >= hers * same, "{both} of {hers} pixels");
  }
  Ok(())
}
