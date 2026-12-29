//! The wing gate, drawn as one piece (R632).
//!
//! Its nine blocks are in no mesh. The middle one is listed with its
//! section, as the hook of the great wings is, and from it the whole gate is
//! drawn here: two leaves in the middle of the wall that slide sideways into
//! it, and a frame that stands out of the wall on both sides and never
//! moves. Everything goes into the textured batch of the frame, which both
//! ways of drawing show, and which a ship takes along with her drift.
//!
//! The picture asleep takes the light of the place. What glows lies over it
//! in tiles of its own, with full light. Of two faces in one plane the first
//! one stays, on both ways of drawing, so the glow is pushed before the
//! picture and from the same corners: then the two never flicker.
//!
//! A gate has to have one block of plain wall at each side and over it. The
//! leaves are not drawn any further into the wall.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::f64::consts::TAU;

use haiku_content::{BlockId, BlockKind, PropertyKey};
use haiku_core::{BlockPos, Vec3};

use crate::gate_art::{
  gate_arrivals, GATE_FRAME, GATE_FRAME_GLOW, GATE_GLOW, GATE_METAL,
  LEAF_INNER, LEAF_WIDE,
};
use crate::scene::Scene;
use crate::texture_atlas::TILE_SIDE;
use crate::texture_id::TextureId;
use crate::textured_batch::TexturedBatch;
use crate::textured_items::light_at;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Half the width of the opening, which is the width of a leaf, in blocks.
const HALF: f64 = 1.5;

/// The height of the opening, in blocks.
const HIGH: f64 = 3.0;

/// Half the thickness of a leaf, in blocks: the pane of the blocks
/// (`block_shapes.rs`).
const LEAF_DEPTH: f64 = 2.0 / 16.0;

/// How far a leaf is drawn on into the wall beside the opening, in blocks,
/// so that no slit shows (APPROX, R632).
const LAP: f64 = 1.0 / 16.0;

/// Half the thickness of the wall, in blocks.
const WALL: f64 = 0.5;

/// How far the frame reaches into the opening, in blocks (APPROX, R632). It
/// is too little for a body to notice, and the blocks know nothing of it.
const LINING: f64 = 1.0 / 16.0;

/// How far the posts of the frame reach over the wall beside the opening,
/// and how far they stand out from it, in blocks (APPROX, R632).
const POST: (f64, f64) = (4.0 / 16.0, 2.0 / 16.0);

/// The same of the two stones at its corners (APPROX, R632).
const CORNER: (f64, f64) = (5.0 / 16.0, 3.0 / 16.0);

/// Half the width of the stone over the middle of the gate, how far it
/// reaches over the wall and how far it stands out, in blocks (APPROX,
/// R632).
const KEY: (f64, f64, f64) = (4.0 / 16.0, 7.0 / 16.0, 4.0 / 16.0);

/// How far before the picture the light lies while it runs, in blocks: its
/// strips do not have the corners of the picture (APPROX, R632).
const LIFT: f64 = 1.0 / 512.0;

/// The part of the way of the light that it needs for the leaves. After it
/// the frame begins to shine, from the floor up (APPROX, R632).
const LEAF_SHARE: f32 = 0.85;

/// How long the white spark is that runs ahead of the light, as a part of
/// the run over a leaf (APPROX, R632).
const SPARK: f32 = 0.06;

/// When the three parts of a post shine, from the floor up, then the stones
/// at the corners, the strip between them, and at last the stone over the
/// middle, as parts of the way of the light (APPROX, R632).
const POST_SHARES: [f32; 3] = [0.88, 0.91, 0.94];
const CORNER_SHARE: f32 = 0.96;
const LINTEL_SHARE: f32 = 0.98;
const KEY_SHARE: f32 = 1.0;

/// The ticks of one breath of the glow, and the part of its brightness that
/// it loses in it (APPROX, R632). A breath is as long as the ship's Heart
/// takes from one beat to the next.
const BREATH_TICKS: f64 = 60.0;
const BREATH_DEPTH: f64 = 0.12;

/// Where the parts of the frame lie in its tile, in texels, as left, top,
/// right and bottom (`FRAME` in gate_art.rs). The strip is the same in every
/// row but for its gem, so `STRIP` may be drawn at any length.
const STRIP: [f32; 4] = [0.0, 0.0, 10.0, 8.0];
const STRIP_WITH_GEM: [f32; 4] = [0.0, 0.0, 10.0, 32.0];
const CORNER_STONE: [f32; 4] = [12.0, 0.0, 24.0, 12.0];
const LEAF_EDGE: [f32; 4] = [24.0, 8.0, 32.0, 12.0];
const KEY_STONE: [f32; 4] = [16.0, 16.0, 32.0, 32.0];

/// A point in the white of the spark.
const WHITE_SPOT: [f32; 4] = [29.0, 3.0, 29.0, 3.0];

/// The light of what glows: full, whatever the light of the place.
const FULL_LIGHT: (f32, f32) = (15.0, 15.0);

/// The shades of faces that look along x, along z, up and down (L6014).
const SHADE_X: f32 = 0.6;
const SHADE_Z: f32 = 0.8;
const SHADE_UP: f32 = 1.0;
const SHADE_DOWN: f32 = 0.5;

/// No tint.
const PLAIN: [f32; 3] = [1.0; 3];

/// The side of a tile in texels, as a length.
const TILE: f32 = TILE_SIDE as f32;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One gate that is being drawn.
///
/// Its points are given as (along, up, across): blocks from the middle of
/// the gate along the wall, over its floor, and from the middle of the wall
/// towards one side of it or, below 0, towards the other.
struct GateDraw<'a> {
  /// Where the triangles go.
  batch: &'a mut TexturedBatch,
  /// The block of the gate, whose tiles it shows.
  block: BlockId,
  /// The middle of the gate at its floor.
  foot: Vec3,
  /// Whether the gate runs along x, and not along z.
  along_x: bool,
  /// The block light and the sky light before the gate, at the side below 0
  /// and at the other one.
  lights: [(f32, f32); 2],
  /// How far the light is on its way, from 0 to 1.
  lit: f32,
  /// The brightness of the glow, from 0 to 1.
  breath: f32,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// Records the wing gate whose middle cell is at `pos` (R632). Records
/// nothing where no gate stands any more: the mesh that names the place may
/// be older than the world.
///
/// A gate that `Scene::gates` names is drawn between its last two ticks, and
/// any other one as its blocks say.
///
/// # Panics
///
/// When a wing gate lacks one of its properties, which the catalog rules
/// out.
pub(crate) fn push_wing_gate(
  batch: &mut TexturedBatch,
  scene: &Scene<'_>,
  pos: BlockPos,
) {
  let world = scene.world;
  let blocks = &world.content().blocks;
  let Some(state) = world.block(pos) else {
    return;
  };
  if blocks.kind_of(state) != BlockKind::WingGate {
    return;
  }
  let value = |key: PropertyKey| {
    let value = blocks.value(state, key);
    value.expect("a wing gate declares its properties")
  };
  let along_x = value(PropertyKey::HorizontalAxis) == 0;
  let partial = scene.partial_tick;
  let sight = scene.gates.iter().find(|sight| sight.at == pos);
  let apart = match sight {
    Some(sight) => sight.parted(partial),
    None => f64::from(value(PropertyKey::Open)),
  };
  let lit = sight.and_then(|sight| sight.lit(partial));
  let light_before = |side: i32| {
    let (dx, dz) = if along_x { (0, side) } else { (side, 0) };
    light_at(world, pos.add(dx, 0, dz))
  };
  let mut draw = GateDraw {
    batch,
    block: blocks.id(BlockKind::WingGate),
    foot: Vec3::new(
      f64::from(pos.x) + 0.5,
      f64::from(pos.y) - 1.0,
      f64::from(pos.z) + 0.5,
    ),
    along_x,
    lights: [light_before(-1), light_before(1)],
    lit: lit.unwrap_or_else(|| f32::from(value(PropertyKey::Lit))),
    breath: breath_at(world.game_time as f64 + f64::from(partial)),
  };
  draw.leaves(apart);
  draw.frame();
}

/// The brightness of the glow at the game time `time` in ticks. A gate
/// before a challenge room breathes with it while a fight runs (R696).
pub(crate) fn breath_at(time: f64) -> f32 {
  let turn = time.rem_euclid(BREATH_TICKS) / BREATH_TICKS * TAU;
  (1.0 - BREATH_DEPTH * (0.5 - 0.5 * turn.cos())) as f32
}

/// The texture coordinates of a face that shows `part` of a tile upright,
/// given in texels as left, top, right and bottom. The corners of the face
/// go from its low left one round it.
fn upright([left, top, right, bottom]: [f32; 4]) -> [[f32; 2]; 4] {
  [[left, bottom], [right, bottom], [right, top], [left, top]]
    .map(|corner| corner.map(|texels| texels / TILE))
}

/// The same for a face that shows `part` lying down, with its left side at
/// the bottom of the face.
fn lying([left, top, right, bottom]: [f32; 4]) -> [[f32; 2]; 4] {
  [[left, top], [left, bottom], [right, bottom], [right, top]]
    .map(|corner| corner.map(|texels| texels / TILE))
}

/// Whether the light that has come as far as `now` shows a texel that it is
/// at when it has come as far as `arrival`: None before that, and then
/// whether the spark is there still.
fn shown(arrival: Option<f32>, now: f32) -> Option<bool> {
  let behind = now - arrival?;
  (behind >= 0.0).then_some(behind < SPARK)
}

impl GateDraw<'_> {
  /// The place in the world of the point `at` of the gate.
  fn point(&self, [along, up, across]: [f64; 3]) -> Vec3 {
    let (x, z) = if self.along_x {
      (along, across)
    } else {
      (across, along)
    };
    self.foot + Vec3::new(x, up, z)
  }

  /// Records a face with the tile of the role `role`.
  fn face(
    &mut self,
    role: usize,
    corners: [[f64; 3]; 4],
    uv: [[f32; 2]; 4],
    light: (f32, f32),
    shade: f32,
  ) {
    let corners = corners.map(|corner| self.point(corner));
    let tile = TextureId::for_part(self.block, role).index() as u32;
    self.batch.push_quad_uv(corners, uv, tile, light, shade, PLAIN);
  }

  /// Records what glows in a face.
  fn glow(
    &mut self,
    role: usize,
    corners: [[f64; 3]; 4],
    uv: [[f32; 2]; 4],
  ) {
    self.face(role, corners, uv, FULL_LIGHT, self.breath);
  }

  /// The light before the gate at the side `side`, -1 or 1.
  fn light_before(&self, side: f64) -> (f32, f32) {
    self.lights[usize::from(side > 0.0)]
  }

  /// The shades of a face that looks across the wall, and of one that looks
  /// along it.
  fn shades(&self) -> (f32, f32) {
    if self.along_x {
      (SHADE_Z, SHADE_X)
    } else {
      (SHADE_X, SHADE_Z)
    }
  }

  /// Records the two leaves, `apart` of the way from shut to open. Open they
  /// are in the wall, where nobody sees them.
  fn leaves(&mut self, apart: f64) {
    if apart >= 1.0 {
      return;
    }
    let out = HALF * apart;
    for hand in [-1.0, 1.0] {
      for side in [-1.0, 1.0] {
        self.leaf_face(hand, side, out);
      }
      if out > 0.0 {
        self.leaf_edge(hand, out);
      }
    }
  }

  /// Records the face at the side `side` of the leaf at the hand `hand`,
  /// which stands `out` blocks from the middle of the gate.
  fn leaf_face(&mut self, hand: f64, side: f64, out: f64) {
    // What has gone further into the wall than `LAP` is left out.
    let seen = HALF.min(HALF + LAP - out);
    let across = side * LEAF_DEPTH;
    let light = self.light_before(side);
    let shade = self.shades().0;
    // The two tiles of a row, each with the part of the leaf that it covers,
    // from the seam, and what is added to that for its texture coordinate.
    for (tile, from, to, shift) in [(0, 0.0, 0.5, 0.5), (1, 0.5, HALF, -0.5)]
    {
      let to = seen.min(to);
      if to <= from {
        continue;
      }
      let (near, far) = (hand * (out + from), hand * (out + to));
      let (left, right) = ((from + shift) as f32, (to + shift) as f32);
      for row in 0..3 {
        let top = HIGH - row as f64;
        let corners = [
          [near, top - 1.0, across],
          [far, top - 1.0, across],
          [far, top, across],
          [near, top, across],
        ];
        let uv = [[left, 1.0], [right, 1.0], [right, 0.0], [left, 0.0]];
        let role = row * 2 + tile;
        if self.lit >= 1.0 {
          self.glow(GATE_GLOW + role, corners, uv);
        }
        self.face(role, corners, uv, light, shade);
      }
    }
    if self.lit > 0.0 && self.lit < 1.0 {
      self.running_light(hand, side, out);
    }
  }

  /// Records the light on its way over the face at the side `side` of the
  /// leaf at the hand `hand`, which stands `out` blocks from the middle: a
  /// strip for every run of texels in a row that shine alike. There are some
  /// hundred of them, for the second or so that it takes.
  fn running_light(&mut self, hand: f64, side: f64, out: f64) {
    let seen = HALF.min(HALF + LAP - out);
    let across = side * (LEAF_DEPTH + LIFT);
    let now = self.lit / LEAF_SHARE;
    let blocks = |texels: usize| texels as f64 / f64::from(TILE_SIDE);
    let tile_side = TILE_SIDE as usize;
    for (y, row) in gate_arrivals().chunks(LEAF_WIDE).enumerate() {
      let mut next = 0;
      while next < LEAF_WIDE {
        let first = next;
        let look = shown(row[first], now);
        next += 1;
        // A strip ends at the edge of a tile, too.
        while next < LEAF_WIDE
          && next != LEAF_INNER
          && shown(row[next], now) == look
        {
          next += 1;
        }
        let Some(spark) = look else {
          continue;
        };
        let (from, to) = (blocks(first), blocks(next).min(seen));
        if to <= from {
          continue;
        }
        let top = HIGH - blocks(y);
        let low = HIGH - blocks(y + 1);
        let (near, far) = (hand * (out + from), hand * (out + to));
        let corners = [
          [near, low, across],
          [far, low, across],
          [far, top, across],
          [near, top, across],
        ];
        if spark {
          self.glow(GATE_FRAME_GLOW, corners, upright(WHITE_SPOT));
          continue;
        }
        let beside = first >= LEAF_INNER;
        let shift = if beside { -0.5 } else { 0.5 };
        let line = (y % tile_side) as f32;
        let uv = upright([
          (from + shift) as f32 * TILE,
          line,
          (to + shift) as f32 * TILE,
          line + 1.0,
        ]);
        let role = y / tile_side * 2 + usize::from(beside);
        self.glow(GATE_GLOW + role, corners, uv);
      }
    }
  }

  /// Records the edge of the leaf at the hand `hand` that the other leaf
  /// touches while the gate is shut.
  fn leaf_edge(&mut self, hand: f64, out: f64) {
    let along = hand * out;
    let corners = [
      [along, 0.0, -LEAF_DEPTH],
      [along, 0.0, LEAF_DEPTH],
      [along, HIGH, LEAF_DEPTH],
      [along, HIGH, -LEAF_DEPTH],
    ];
    let uv = upright(LEAF_EDGE);
    if self.lit >= 1.0 {
      self.glow(GATE_FRAME_GLOW, corners, uv);
    }
    let [one, other] = self.lights;
    let light = (one.0.max(other.0), one.1.max(other.1));
    let shade = self.shades().1;
    self.face(GATE_FRAME, corners, uv, light, shade);
  }

  /// Records the frame on both sides of the wall: a post at each hand, a
  /// strip over the opening, and the three stones.
  fn frame(&mut self) {
    let inner = HALF - LINING;
    let below = HIGH - LINING;
    for side in [-1.0, 1.0] {
      for hand in [-1.0, 1.0] {
        let post = (hand * inner, hand * (HALF + POST.0));
        for (row, share) in POST_SHARES.into_iter().enumerate() {
          let low = row as f64;
          let part = if row == 1 { STRIP_WITH_GEM } else { STRIP };
          let up = (low, below.min(low + 1.0));
          self.stone(post, up, (side, POST.1), upright(part), share);
        }
        let lintel = (hand * KEY.0, hand * inner);
        let up = (below, HIGH + POST.0);
        let uv = lying(STRIP);
        self.stone(lintel, up, (side, POST.1), uv, LINTEL_SHARE);
        let corner = (hand * inner, hand * (HALF + CORNER.0));
        let up = (below, HIGH + CORNER.0);
        let uv = upright(CORNER_STONE);
        self.stone(corner, up, (side, CORNER.1), uv, CORNER_SHARE);
      }
      let up = (below, HIGH + KEY.1);
      let uv = upright(KEY_STONE);
      self.stone((-KEY.0, KEY.0), up, (side, KEY.2), uv, KEY_SHARE);
    }
  }

  /// Records one part of the frame at the side `side` of the wall, from
  /// `along.0` to `along.1` and from `up.0` to `up.1`, that stands `out`
  /// blocks out of the wall and reaches back to the leaves. Its front shows
  /// `uv` of the tile of the frame and shines from `share` of the way of the
  /// light on.
  fn stone(
    &mut self,
    along: (f64, f64),
    up: (f64, f64),
    (side, out): (f64, f64),
    uv: [[f32; 2]; 4],
    share: f32,
  ) {
    let (from, to) = along;
    let (low, high) = up;
    let (front, back) = (side * (WALL + out), side * LEAF_DEPTH);
    let light = self.light_before(side);
    let (shade, shade_beside) = self.shades();
    let corners = [
      [from, low, front],
      [to, low, front],
      [to, high, front],
      [from, high, front],
    ];
    if self.lit >= share {
      self.glow(GATE_FRAME_GLOW, corners, uv);
    }
    self.face(GATE_FRAME, corners, uv, light, shade);
    // The rest is plain metal, a block of it to a tile. The back is seen in
    // the slot of the leaves when they are gone.
    let texels = |blocks: f64| blocks.abs().min(1.0) as f32 * TILE;
    let uv = upright([0.0, 0.0, texels(to - from), texels(high - low)]);
    let corners = corners.map(|[at, height, _]| [at, height, back]);
    self.face(GATE_METAL, corners, uv, light, shade);
    let deep = texels(front - back);
    let uv = upright([0.0, 0.0, deep, texels(high - low)]);
    for along in [from, to] {
      let corners = [
        [along, low, front],
        [along, low, back],
        [along, high, back],
        [along, high, front],
      ];
      self.face(GATE_METAL, corners, uv, light, shade_beside);
    }
    let uv = upright([0.0, 0.0, texels(to - from), deep]);
    for (up, shade) in [(low, SHADE_DOWN), (high, SHADE_UP)] {
      let corners = [
        [from, up, front],
        [to, up, front],
        [to, up, back],
        [from, up, back],
      ];
      self.face(GATE_METAL, corners, uv, light, shade);
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  use haiku_content::Content;
  use haiku_core::{
    gate_cells, Axis, ChunkPos, DimensionHeights, Drift, GateSight, Rng,
  };
  use haiku_items::BlockEntities;
  use haiku_mobs::EntityStore;
  use haiku_player::{GameMode, Player};
  use haiku_world::{Chunk, SetBlockFlags, World};

  use crate::gate_art::gate_texels;
  use crate::textured_triangle::TexturedTriangle;

  /// The middle cell of the gate of the tests.
  const AT: BlockPos = BlockPos::new(8, 71, 8);

  /// What a gate along `along` records with its blocks `open` and `lit`,
  /// while the scene names `gates`.
  fn drawn(
    along: Axis,
    (open, lit): (u8, u8),
    gates: &[GateSight],
  ) -> TexturedBatch {
    let c = Content::get();
    let mut world = World::new(0, Rng::new(1), c);
    let heights = DimensionHeights::OVERWORLD;
    world.insert_chunk(Chunk::new(ChunkPos::new(0, 0), heights));
    let gate = c.blocks.default_state(BlockKind::WingGate);
    let axis = u8::from(along == Axis::Z);
    let state = [
      (PropertyKey::HorizontalAxis, axis),
      (PropertyKey::Open, open),
      (PropertyKey::Lit, lit),
    ]
    .into_iter()
    .fold(gate, |s, (key, v)| c.blocks.with_value(s, key, v));
    for (cell, at) in (0..9).zip(gate_cells(AT, along)) {
      let state = c.blocks.with_value(state, PropertyKey::GateCell, cell);
      world
        .set_block(at, state, SetBlockFlags::RAW)
        .expect("the cell lies in the loaded chunk");
    }
    recorded(&world, gates)
  }

  /// What is recorded for a gate at `AT` in `world`.
  fn recorded(world: &World, gates: &[GateSight]) -> TexturedBatch {
    let c = Content::get();
    let feet = Vec3::new(1.5, 70.0, 1.5);
    let scene = Scene {
      world,
      player: &Player::new(feet, GameMode::Survival, c),
      entities: &EntityStore::new(c),
      block_entities: &BlockEntities::new(),
      partial_tick: 0.0,
      look: None,
      target: None,
      show_hitboxes: false,
      show_chunk_borders: false,
      hide_hand: false,
      seconds: 0.0,
      portal: 0.0,
      ships: &[],
      gates,
      tallies: &[],
      eye_drift: Drift::NONE,
      veil: None,
      sight: None,
    };
    let mut batch = TexturedBatch::new();
    push_wing_gate(&mut batch, &scene, AT);
    batch
  }

  /// A gate with its leaves at `way` of theirs and its light at `light`.
  fn sight(way: f32, light: Option<f32>) -> [GateSight; 1] {
    [GateSight {
      at: AT,
      way: (way, way),
      light: light.map(|light| (light, light)),
    }]
  }

  /// The role of the tile of `tri` among the tiles of the gate.
  fn role(tri: &TexturedTriangle) -> usize {
    let block = Content::get().blocks.id(BlockKind::WingGate);
    tri.tile as usize - TextureId::for_part(block, 0).index()
  }

  /// The corners of `tri` as (along, up, across) of a gate along `along`.
  fn corners(tri: &TexturedTriangle, along: Axis) -> [[f64; 3]; 3] {
    tri.corners.map(|p| {
      let (x, z) = (p.x - 8.5, p.z - 8.5);
      if along == Axis::X {
        [x, p.y - 70.0, z]
      } else {
        [z, p.y - 70.0, x]
      }
    })
  }

  /// How many quads of `batch` show a tile whose role is in `roles`.
  fn quads(batch: &TexturedBatch, roles: std::ops::Range<usize>) -> usize {
    let tris = batch.triangles().iter();
    tris.filter(|tri| roles.contains(&role(tri))).count() / 2
  }

  #[test]
  fn r632_a_shut_gate_shows_the_whole_picture_on_both_sides() {
    let tiles: Vec<Vec<u32>> = (0..6).map(gate_texels).collect();
    for along in [Axis::X, Axis::Z] {
      let batch = drawn(along, (0, 0), &[]);
      assert_eq!(quads(&batch, 0..6), 24, "two leaves, two sides");
      assert_eq!(quads(&batch, 6..12), 0, "asleep nothing glows");
      let mut seen = [0; 2];
      for quad in batch.triangles().chunks(2) {
        if role(&quad[0]) >= 6 {
          continue;
        }
        // The first triangle has the low corner at the seam, and the high
        // one away from it.
        let [low, _, high] = corners(&quad[0], along);
        let [from, _, to] = quad[0].uv;
        assert_eq!(low[2].abs(), LEAF_DEPTH);
        let part = |at: f64, a: f64, b: f64| (at - a) / (b - a);
        for i in 0..96 * 96 {
          let (x, y) = (i % 96, i / 96);
          let along = (x as f64 + 0.5) / 32.0 - HALF;
          let up = HIGH - (y as f64 + 0.5) / 32.0;
          let across = part(along, low[0], high[0]);
          let rise = part(up, low[1], high[1]);
          let within = 0.0..1.0;
          if !within.contains(&across) || !within.contains(&rise) {
            continue;
          }
          let mix = |a: f32, b: f32, t: f64| a + (b - a) * t as f32;
          let u = (mix(from[0], to[0], across) * 32.0) as usize;
          let v = (mix(from[1], to[1], rise) * 32.0) as usize;
          let texel = tiles[role(&quad[0])][v * 32 + u];
          // The same texel of the picture, counted from the seam.
          let from_seam = if x < 48 { 47 - x } else { x - 48 };
          let (tile, column) = if from_seam < 16 {
            (y / 32 * 2, 16 + from_seam)
          } else {
            (y / 32 * 2 + 1, from_seam - 16)
          };
          assert_eq!(texel, tiles[tile][y % 32 * 32 + column], "{x}, {y}");
          seen[usize::from(low[2] > 0.0)] += 1;
        }
      }
      assert_eq!(seen, [96 * 96; 2], "every texel once on each side");
    }
  }

  #[test]
  fn r632_the_leaves_go_into_the_wall_at_both_hands() {
    for along in [Axis::X, Axis::Z] {
      let mut gap = -1.0;
      for step in 0..=12 {
        let way = step as f32 / 12.0;
        let batch = drawn(along, (0, 1), &sight(way, None));
        let leaves = batch.triangles().iter().filter(|t| role(t) < 12);
        let places: Vec<f64> = leaves
          .flat_map(|tri| corners(tri, along))
          .map(|corner| corner[0])
          .collect();
        let half = haiku_core::gate_gap(way) / 2.0;
        assert!(half > gap, "they go on at step {step}");
        gap = half;
        if step == 12 {
          assert!(places.is_empty(), "both are in the wall");
          continue;
        }
        let nearest = places.iter().map(|p| p.abs()).fold(9.0, f64::min);
        let farthest = places.iter().map(|p| p.abs()).fold(0.0, f64::max);
        assert!((nearest - half).abs() < 1e-9, "{nearest}, {half}");
        assert!(farthest <= HALF + LAP + 1e-9, "{farthest} is too far");
        // As much at one hand as at the other.
        let sum: f64 = places.iter().sum();
        assert!(sum.abs() < 1e-6, "{sum}");
      }
    }
  }

  #[test]
  fn r632_without_a_sight_the_blocks_say_how_a_gate_is() {
    for (open, lit) in [(0, 0), (0, 1), (1, 0), (1, 1)] {
      let batch = drawn(Axis::Z, (open, lit), &[]);
      let leaves = if open == 1 { 0 } else { 24 };
      let glow = leaves * usize::from(lit);
      assert_eq!(quads(&batch, 0..6), leaves, "{open}, {lit}");
      assert_eq!(quads(&batch, 6..12), glow, "{open}, {lit}");
      // The frame stands whatever the leaves do: eleven parts at a side.
      assert_eq!(quads(&batch, 12..13), 22, "{open}, {lit}");
      assert_eq!(quads(&batch, 13..14), 22 * usize::from(lit));
    }
    // A gate on its way is drawn as its sight says, and the sight of
    // another one is not its own.
    let batch = drawn(Axis::Z, (1, 1), &sight(0.0, Some(0.0)));
    assert_eq!((quads(&batch, 0..6), quads(&batch, 6..12)), (24, 0));
    let mut other = sight(0.0, Some(0.0));
    other[0].at = AT.add(0, 0, 30);
    let batch = drawn(Axis::Z, (1, 1), &other);
    assert_eq!(quads(&batch, 0..6), 0);
  }

  #[test]
  fn r632_what_glows_lies_in_the_very_corners_of_the_picture() {
    // Both ways of drawing keep the first of two faces at one depth, so the
    // glow is recorded first, with the corners of the face under it.
    let batch = drawn(Axis::Z, (0, 1), &sight(0.3, None));
    let tris = batch.triangles();
    let mut met = 0;
    for (i, tri) in tris.iter().enumerate() {
      let of = role(tri);
      if !(6..12).contains(&of) && of != 13 {
        continue;
      }
      let under = &tris[i + 2];
      let beneath = if of == 13 { 12 } else { of - 6 };
      assert_eq!(role(under), beneath);
      assert_eq!((under.corners, under.uv), (tri.corners, tri.uv));
      assert_eq!((tri.block_light, tri.sky_light), FULL_LIGHT);
      met += 1;
    }
    assert_eq!(met, (24 + 2 + 22) * 2, "leaves, their edges, the frame");
  }

  #[test]
  fn r632_the_light_runs_over_the_leaves_and_then_up_the_frame() {
    let lit = |part: f32| {
      let batch = drawn(Axis::Z, (0, 0), &sight(0.0, Some(part)));
      let glow = batch.triangles().iter().filter(|tri| {
        (6..12).contains(&role(tri)) || role(tri) == 13
      });
      // The area of what shines on the leaves and on the frame.
      let mut area = [0.0; 2];
      for tri in glow {
        let [a, b, c] = corners(tri, Axis::Z);
        let flat = [b[0] - a[0], b[1] - a[1], c[0] - a[0], c[1] - a[1]];
        let size = (flat[0] * flat[3] - flat[1] * flat[2]).abs() / 2.0;
        area[usize::from(a[2].abs() > WALL)] += size;
      }
      area
    };
    assert_eq!(lit(0.0), [0.0; 2], "asleep");
    let mut before = [0.0; 2];
    for part in [0.1, 0.3, 0.5, 0.7, 0.84] {
      let now = lit(part);
      assert!(now[0] > before[0], "{part}: {now:?} after {before:?}");
      assert_eq!(now[1], 0.0, "{part}: the frame waits");
      before = now;
    }
    // Over the leaves it lights the texels that glow, and those alone.
    let glowing = gate_arrivals().iter().flatten().count();
    let whole = glowing as f64 * 4.0 / (32.0 * 32.0);
    assert!((lit(0.9)[0] - whole).abs() < 1e-6, "{:?}", lit(0.9));
    assert!(lit(0.9)[1] > 0.0 && lit(0.95)[1] > lit(0.9)[1]);
    assert!(lit(1.0)[1] > lit(0.99)[1], "the stone over it comes last");
  }

  #[test]
  fn r632_the_frame_leaves_the_opening_free() {
    for along in [Axis::X, Axis::Z] {
      let batch = drawn(along, (1, 1), &[]);
      assert!(quads(&batch, 14..15) > 0, "it has sides");
      for corner in batch.triangles().iter().flat_map(|t| corners(t, along))
      {
        let [at, up, across] = corner;
        let beside = at.abs() >= HALF - LINING - 1e-9;
        let over = up >= HIGH - LINING - 1e-9;
        assert!(beside || over, "{corner:?} stands in the way");
        assert!((-1e-9..=HIGH + 0.5).contains(&up), "{corner:?}");
        assert!(at.abs() <= HALF + 0.5, "{corner:?}");
        assert!((LEAF_DEPTH - 1e-9..=0.75).contains(&across.abs()));
      }
    }
  }

  #[test]
  fn r632_a_gate_takes_the_light_before_each_of_its_sides() {
    let c = Content::get();
    let mut world = World::new(0, Rng::new(1), c);
    let heights = DimensionHeights::OVERWORLD;
    world.insert_chunk(Chunk::new(ChunkPos::new(0, 0), heights));
    let gate = c.blocks.default_state(BlockKind::WingGate);
    let roof = c.blocks.default_state(BlockKind::Bedrock);
    // The gate runs along x. Its side towards z lies under the open sky, and
    // the other one under a roof.
    for (at, state) in [(AT, gate), (AT.add(0, 3, -1), roof)] {
      world
        .set_block(at, state, SetBlockFlags::RAW)
        .expect("the cell is loaded");
    }
    world.finish_chunk(ChunkPos::new(0, 0));
    let batch = recorded(&world, &[]);
    let light_of = |outside: bool| {
      let leaf = batch.triangles().iter().find(|tri| {
        let across = corners(tri, Axis::X)[0][2];
        role(tri) < 6 && (across > 0.0) == outside
      });
      leaf.expect("a leaf has two sides").sky_light
    };
    assert_eq!(light_of(true), 15.0, "the open sky");
    assert!(light_of(false) < 15.0, "{}", light_of(false));
  }

  #[test]
  fn r632_the_glow_breathes_a_little_and_a_gate_that_is_gone_is_not_drawn() {
    assert_eq!(breath_at(0.0), 1.0);
    let breaths = (0..600).map(|tick| breath_at(f64::from(tick) / 10.0));
    let least = breaths.fold(1.0_f32, f32::min);
    assert!((least - 0.88).abs() < 1e-3, "{least}");
    assert_eq!(breath_at(15.0), breath_at(15.0 + BREATH_TICKS));
    let c = Content::get();
    let mut world = World::new(0, Rng::new(1), c);
    assert!(recorded(&world, &[]).triangles().is_empty(), "not loaded");
    let heights = DimensionHeights::OVERWORLD;
    world.insert_chunk(Chunk::new(ChunkPos::new(0, 0), heights));
    let gates = sight(0.5, Some(1.0));
    assert!(recorded(&world, &gates).triangles().is_empty(), "air");
  }
}
