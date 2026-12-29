//! The gates before the challenge rooms, drawn as one piece each
//! (docs/challenge_gates_design.md; R696).
//!
//! Their blocks are in no mesh. The session lists the gates that a frame
//! shows (`Scene::tallies`), and here each of them is recorded: its parts,
//! moved to where they are (`tally_pose.rs`), into the textured batch, and
//! the light round its marks into the glow batch. Both ways of drawing show
//! both batches. All lengths are texels of the art, 32 to a block, until a
//! corner is recorded.
//!
//! The dull picture takes the light of the place. What shines lies over it
//! in tiles of its own, with full light. Of two faces in one plane the first
//! one stays, on both ways of drawing, so what shines is pushed before the
//! picture and from the same corners. Only while a light is on its way over
//! a face, its lit part has other corners, and then it lies a hair before
//! the rest.
//!
//! Only what looks at the eye is recorded.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{
  hash_block, Axis, BlockPos, TallySight, TallyTrack, Vec3,
  TALLY_PICTURE_TICKS,
};

use crate::glow_batch::GlowBatch;
use crate::scene::Scene;
use crate::tally_face::TallyFace;
use crate::tally_group::TallyGroup;
use crate::tally_halo::{
  stroke_area, tally_floor, tally_halos, HaloCorner, TallyHalo, CUT_PLACE,
};
use crate::tally_look::TallyLook;
use crate::tally_model::{tally_models, TallyModel};
use crate::tally_numbers::{
  tally_bubbles, tally_chain, tally_cut, LAP, OPENING,
};
use crate::tally_paint::BUBBLE_SPOTS;
use crate::tally_pose::{tally_pose, TallyPose};
use crate::tally_quad::TallyQuad;
use crate::tally_shine::TallyShine;
use crate::tally_side::TallySide;
use crate::tally_tiles::PAINT_TILE;
use crate::texture_atlas::TextureAtlas;
use crate::textured_batch::TexturedBatch;
use crate::textured_items::light_at;
use crate::view_frustum::ViewFrustum;
use crate::wing_gate::breath_at;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The texels of a block.
const BLOCK: f64 = 32.0;

/// Half the width and the height of the opening, in blocks.
const HALF_WIDE: f64 = 1.5;
const HIGH: f64 = 4.0;

/// How far a gate with all that moves reaches from the middle of its foot,
/// in blocks: to each side, down and up. The door of gate 1 swings 2.9
/// blocks into the room, and the crown of gate 5 ends 5.9 over the floor
/// (APPROX, R696).
const REACH: (f64, f64, f64) = (4.5, 0.5, 6.0);

/// Half the thickness of the wall.
const WALL: f64 = 16.0;

/// How far the light on its way lies before the picture, in texels: 1/512 of
/// a block, as in the wing gate (APPROX, R696).
const LIFT: f64 = 1.0 / 16.0;

/// How far beside the opening the frame on the other side of the wall is
/// drawn, in texels. Beyond that the wall hides it but for one who stands in
/// the opening nearly (APPROX, R696).
const THROUGH: f64 = 16.0;

/// How far before the middle of the wall the skirts lie: over all that moves
/// (APPROX, R696).
const SKIRT_DEPTH: f64 = 6.5;

/// The same of the skirts round the four strokes of gate 5: behind the
/// fifth, or they would show as bands on it while it is not lit (APPROX,
/// R696).
const SKIRT_UNDER: f64 = 4.65;

/// The part of a stroke that has to be left in the opening for the whole
/// light of its skirt, as one over it: after it the light goes with the
/// stroke (APPROX, R696).
const LAST_PART: f64 = 4.0;

/// How far over the floor its light lies (APPROX, R696).
const FLOOR_OVER: f64 = 0.8;

/// How far before the middle of the wall the bubbles of gate 4 lie, over the
/// glass (APPROX, R696).
const BUBBLE_DEPTH: f64 = 4.35;

/// The brightness of the lamps of gate 2, then the depth, the pace and the
/// beginning of each of the two waves in it (APPROX, R696).
const LAMPS: f64 = 0.92;
const LAMP_WAVES: [(f64, f64, f64); 2] =
  [(0.05, 0.37, 0.0), (0.03, 1.13, 1.0)];

/// The blink of the helm over gate 3: it comes once in each span of so many
/// ticks, at one of the first ones, so that 90 to 160 ticks lie between two
/// of them, and lasts so long (APPROX, R696).
const BLINK_SPAN: f64 = 125.0;
const BLINK_SHIFTS: u64 = 36;
const BLINK_TICKS: f64 = 3.0;

/// What mixes the blinks (own choice, R696).
const BLINK_SALT: u64 = 0x5441_4C4C_5900_0696;

/// How far the pupil of gate 5 goes aside after him, how far beside the
/// middle he stands when it has gone all that way, and how far it goes down,
/// in texels (APPROX, R696).
const GAZE: (f64, f64, f64) = (2.0, 24.0, 1.0);

/// The blocks before the wall at which it looks down half that way. It goes
/// down over half a block, so that it never trembles (APPROX, R696).
const GAZE_NEAR: f64 = 6.0;

/// The light of what shines: full, whatever the light of the place.
const FULL_LIGHT: (f32, f32) = (15.0, 15.0);

/// The shades of faces that look along x, along z, up and down (L6014).
const SHADE_X: f64 = 0.6;
const SHADE_Z: f64 = 0.8;
const SHADE_UP: f64 = 1.0;
const SHADE_DOWN: f64 = 0.5;

/// No tint.
const PLAIN: [f32; 3] = [1.0; 3];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One gate that is being recorded.
struct TallyDraw<'a> {
  /// Where the faces go, and where the light goes that is added.
  batch: &'a mut TexturedBatch,
  glow: &'a mut GlowBatch,
  /// The first tile of the gates in the sheet.
  first_tile: u32,
  /// The gate.
  sight: &'a TallySight,
  /// The part of the way from the last tick to this one.
  partial: f32,
  /// The game time in ticks, for what moves by itself.
  time: f64,
  /// How far it is awake.
  shine: TallyShine,
  /// The left top corner of the opening in the middle of the wall, in the
  /// world, and the ways to the right and out of the arena, a block long.
  corner: Vec3,
  right: Vec3,
  out: Vec3,
  /// The eye in the art, and how far the pupil has gone after it.
  eye: Vec3,
  gaze: (f64, f64),
  /// The block light and the sky light before the gate, outside the arena
  /// and in it.
  lights: [(f32, f32); 2],
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// Records the gates of `scene` that `view` reaches, as its eye sees them.
pub(crate) fn push_tally_gates(
  (batch, glow): (&mut TexturedBatch, &mut GlowBatch),
  scene: &Scene<'_>,
  atlas: &TextureAtlas,
  view: &ViewFrustum,
) {
  for sight in scene.tallies {
    let foot = foot_of(sight);
    let (beside, under, over) = REACH;
    let low = foot - Vec3::new(beside, under, beside);
    let high = foot + Vec3::new(beside, over, beside);
    if view.reaches(low, high) {
      let batches = (&mut *batch, &mut *glow);
      push_tally_gate(batches, scene, atlas, sight, view.eye());
    }
  }
}

/// Records the gate `sight` as `eye` sees it at `scene.partial_tick`.
///
/// # Panics
///
/// When there is no gate of its level, or its arena is up or down.
fn push_tally_gate(
  (batch, glow): (&mut TexturedBatch, &mut GlowBatch),
  scene: &Scene<'_>,
  atlas: &TextureAtlas,
  sight: &TallySight,
  eye: Vec3,
) {
  let partial = scene.partial_tick;
  let outside = sight.arena.opposite();
  let way = |(x, y, z): (i32, i32, i32)| {
    Vec3::new(f64::from(x), f64::from(y), f64::from(z))
  };
  let right = way(sight.arena.rotate_cw().offset());
  let out = way(outside.offset());
  let corner =
    foot_of(sight) + Vec3::new(0.0, HIGH, 0.0) - right * HALF_WIDE;
  let off = (eye - corner) * BLOCK;
  let eye = Vec3::new(off.dot(right), -off.y, off.dot(out));
  let before = sight.foot.add(0, 1, 0);
  let lights = [outside, sight.arena]
    .map(|side| light_at(scene.world, before.offset(side)));
  let mut draw = TallyDraw {
    batch,
    glow,
    first_tile: atlas.tally_tile(0).index() as u32,
    sight,
    partial,
    time: scene.world.game_time as f64 + f64::from(partial),
    shine: TallyShine::of(sight.level, sight.light, partial),
    corner,
    right,
    out,
    eye,
    gaze: gaze_at(eye),
    lights,
  };
  for model in tally_models(sight.level) {
    draw.model(model);
  }
  match sight.level {
    1 if sight.whole => draw.chain(),
    4 if sight.whole && draw.shine.lives => draw.bubbles(),
    5 => draw.cut(),
    _ => {}
  }
  draw.skirts();
  draw.floor();
}

/// The middle of the gate `sight` on its floor, in the world.
fn foot_of(sight: &TallySight) -> Vec3 {
  let BlockPos { x, y, z } = sight.foot;
  Vec3::new(f64::from(x) + 0.5, f64::from(y), f64::from(z) + 0.5)
}

/// How far the pupil of gate 5 goes after an eye at `eye` in the art.
fn gaze_at(eye: Vec3) -> (f64, f64) {
  let (aside, whole, down) = GAZE;
  let beside = eye.x - HALF_WIDE * BLOCK;
  let away = (eye.z.abs() - WALL) / BLOCK;
  let near = (GAZE_NEAR - away) * 2.0 + 0.5;
  (
    (beside / whole).clamp(-1.0, 1.0) * aside,
    near.clamp(0.0, 1.0) * down,
  )
}

/// The brightness of the lamps of gate 2 at the time `time` in ticks.
fn lamps_at(time: f64) -> f64 {
  let waves = LAMP_WAVES.map(|(depth, pace, begins)| {
    depth * (pace * time + begins).sin()
  });
  LAMPS + waves[0] + waves[1]
}

/// Whether the helm of the gate at `foot` has its eyes shut at the time
/// `time` in ticks.
fn blinks(foot: BlockPos, time: f64) -> bool {
  let span = (time / BLINK_SPAN).floor();
  let shift = hash_block(span as i64, BLINK_SALT, foot) % BLINK_SHIFTS;
  let into = time - span * BLINK_SPAN - shift as f64;
  (0.0..BLINK_TICKS).contains(&into)
}

impl TallyDraw<'_> {
  /// The place in the world of the point `at` of the art.
  fn world(&self, at: Vec3) -> Vec3 {
    let up = Vec3::new(0.0, at.y / BLOCK, 0.0);
    let across = self.right * (at.x / BLOCK) + self.out * (at.z / BLOCK);
    self.corner + across - up
  }

  /// Where `group` is.
  fn pose(&self, group: TallyGroup) -> TallyPose {
    tally_pose(self.sight, group, self.partial, self.gaze)
  }

  /// Where `track` of the gate is, in texels or degrees.
  fn track(&self, track: TallyTrack) -> f64 {
    f64::from(self.sight.track(track, self.partial))
  }

  /// The brightness of what shines in `look`.
  fn brightness(&self, look: TallyLook) -> f32 {
    match look {
      TallyLook::Wave => breath_at(self.time),
      TallyLook::Calm if self.sight.level == 2 => {
        lamps_at(self.time) as f32
      }
      TallyLook::Rest | TallyLook::Calm => 1.0,
    }
  }

  /// Records a face with corners in the art and the tile number `tile` of
  /// the gates.
  fn quad(
    &mut self,
    corners: [Vec3; 4],
    uv: [[f32; 2]; 4],
    tile: u32,
    light: (f32, f32),
    shade: f32,
  ) {
    let corners = corners.map(|corner| self.world(corner));
    let tile = self.first_tile + tile;
    self.batch.push_quad_uv(corners, uv, tile, light, shade, PLAIN);
  }

  /// Records the face `face` of a part that is at `pose`.
  fn face(
    &mut self,
    face: &TallyFace,
    pose: &TallyPose,
    tile: u32,
    (light, shade): ((f32, f32), f32),
  ) {
    let corners =
      face.corners().map(|[x, y, z]| pose.point(Vec3::new(x, y, z)));
    self.quad(corners, face.uv(), tile, light, shade);
  }

  /// Records a face that shows the painted tile, in a light of its own.
  fn painted(&mut self, quad: &TallyQuad) {
    let shade = if self.shine.is_red() {
      self.brightness(TallyLook::Wave)
    } else {
      1.0
    };
    self.quad(quad.corners, quad.uv(), PAINT_TILE, FULL_LIGHT, shade);
  }

  /// Whether this frame shows `model`, which is one picture of its part.
  fn shows(&self, model: &TallyModel) -> bool {
    let picture = model.part.picture;
    if model.part.name == "lids" {
      return self.shine.lids == Some(picture);
    }
    if model.pictures == 1 || !self.shine.lives {
      return picture == 0;
    }
    let round = (model.pictures as u32 * TALLY_PICTURE_TICKS) as f64;
    let ticks = self.time.rem_euclid(round) as usize;
    picture == ticks / TALLY_PICTURE_TICKS as usize
  }

  /// Where a part of `model` at `pose` may be seen, as left, top, right and
  /// bottom in the art before it has moved, or None when all of it may.
  /// Some of the parts go into the stone or the floor beside the opening,
  /// and of the frame on the other side of the wall one sees only what is
  /// near the opening.
  fn window(
    &self,
    model: &TallyModel,
    pose: &TallyPose,
  ) -> Option<[f64; 4]> {
    let group = model.part.group;
    let [left, top, right, bottom] = OPENING;
    if group.slides(self.sight.level) && !group.is_wheel() {
      let (x, y) = (pose.from.x, pose.from.y);
      return Some([left - x, top - y, right - x, bottom - y]);
    }
    let more = THROUGH - LAP;
    self
      .is_beyond(model)
      .then_some([left - more, top - more, right + more, bottom + more])
  }

  /// Whether `model` stands on the other side of the wall from the eye, and
  /// never leaves it. The drawbar of gate 2 goes aside there, but the plank
  /// of gate 1 comes out with the door.
  fn is_beyond(&self, model: &TallyModel) -> bool {
    let (front, back) = model.depth;
    let stands = match model.part.group {
      TallyGroup::Still | TallyGroup::Pupil => true,
      TallyGroup::Bar => self.sight.level == 2,
      _ => false,
    };
    let beyond = (self.eye.z > WALL && front < 0.0)
      || (self.eye.z < -WALL && back > 0.0);
    stands && beyond
  }

  /// Whether nobody can see through the gate: gates 2, 4 and 5 have no hole
  /// while they are shut.
  fn is_tight(&self) -> bool {
    let tight = matches!(self.sight.level, 2 | 4 | 5);
    tight && self.track(TallyTrack::Leaf) <= 0.0
  }

  /// Whether a wheel at `pose` has gone into the wall beside the opening.
  fn is_gone(&self, model: &TallyModel, pose: &TallyPose) -> bool {
    let part = model.part;
    let half = part.wide as f64 * 0.5;
    let (x, y) = (f64::from(part.x) + half, f64::from(part.y) + half);
    let middle = pose.point(Vec3::new(x, y, 0.0)).x;
    let [left, _, right, _] = OPENING;
    middle + half < left || middle - half > right
  }

  /// Records what the eye sees of `model`.
  fn model(&mut self, model: &'static TallyModel) {
    if !self.shows(model) || (self.is_beyond(model) && self.is_tight()) {
      return;
    }
    let group = model.part.group;
    let pose = self.pose(group);
    if group.is_wheel() && self.is_gone(model, &pose) {
      return;
    }
    let window = self.window(model, &pose);
    let eye = pose.taken_back(self.eye);
    let lit = self.shine.reached(model.marks);
    // The helm of gate 3 is all that shines in its frame.
    let dark = self.sight.level == 3
      && model.part.name == "frame"
      && self.shine.lives
      && blinks(self.sight.foot, self.time);
    let edges = if self.sight.whole {
      &model.edges[..]
    } else {
      &[]
    };
    for face in model.faces.iter().chain(edges) {
      if !face.looks_at(eye) {
        continue;
      }
      let seen = match window {
        Some(area) => face.within(area),
        None => Some(*face),
      };
      let Some(face) = seen else {
        continue;
      };
      let place = self.light_on(model, face.side, &pose);
      if !dark && self.shining(&face, &pose, &lit) {
        continue;
      }
      self.face(&face, &pose, face.dull, place);
    }
    if self.shine.white > 0.0 {
      self.flash(model, &pose, eye);
    }
  }

  /// Records what shines on `face` of a part at `pose`, on which the light
  /// has reached the places `lit`. Tells whether that is all of the face.
  fn shining(
    &mut self,
    face: &TallyFace,
    pose: &TallyPose,
    lit: &[[f64; 4]],
  ) -> bool {
    let calm = TallyLook::Calm;
    let over = lit.iter().any(|&area| face.within(area) == Some(*face));
    let look = if over { calm } else { self.shine.under };
    if let (false, Some(tile)) = (over, face.shines[calm.index()]) {
      let light = (FULL_LIGHT, self.brightness(calm));
      for part in lit.iter().filter_map(|&area| face.within(area)) {
        self.face(&part.lifted(LIFT), pose, tile, light);
      }
    }
    if let Some(tile) = face.shines[look.index()] {
      let light = (FULL_LIGHT, self.brightness(look));
      self.face(face, pose, tile, light);
    }
    face.whole[look.index()]
  }

  /// The light of the place on a face of `model` that looks to `side`, and
  /// its shade there.
  fn light_on(
    &self,
    model: &TallyModel,
    side: TallySide,
    pose: &TallyPose,
  ) -> ((f32, f32), f32) {
    let [outside, inside] = self.lights;
    let (front, back) = model.depth;
    let most = (outside.0.max(inside.0), outside.1.max(inside.1));
    let light = match side {
      TallySide::Front => outside,
      TallySide::Back => {
        // The back of a leaf that has swung out is in the room as well.
        let shut = pose.ways[2].z.clamp(0.0, 1.0) as f32;
        let mix = |a: f32, b: f32| a + (b - a) * shut;
        (mix(outside.0, inside.0), mix(outside.1, inside.1))
      }
      _ if front > 0.0 && back < 0.0 => most,
      _ if front > 0.0 => outside,
      _ => inside,
    };
    let (axis, sign) = side.way();
    let way = pose.ways[axis] * sign;
    // Along the wall and out of it, as x and z are in the world.
    let (along, out) = if self.sight.arena.axis() == Axis::Z {
      (SHADE_X, SHADE_Z)
    } else {
      (SHADE_Z, SHADE_X)
    };
    let upright = if way.y < 0.0 { SHADE_UP } else { SHADE_DOWN };
    let shade = way.x * way.x * along
      + way.y * way.y * upright
      + way.z * way.z * out;
    (light, shade as f32)
  }

  /// Adds white light over the marks of `model` at `pose`, which `eye` sees
  /// from the side of the art on which it is.
  fn flash(&mut self, model: &TallyModel, pose: &TallyPose, eye: Vec3) {
    let (front, back) = model.depth;
    let depth = if eye.z > front {
      front + 2.0 * LIFT
    } else if eye.z < back {
      back - 2.0 * LIFT
    } else {
      return;
    };
    let light = [[self.shine.white; 3]; 3];
    for &[left, top, right, bottom] in &model.flashes {
      let at = [(left, bottom), (right, bottom), (right, top), (left, top)];
      let [a, b, c, d] =
        at.map(|(x, y)| self.world(pose.point(Vec3::new(x, y, depth))));
      self.glow.push([a, b, c], light);
      self.glow.push([a, c, d], light);
    }
  }

  /// Records the chain of gate 1. It hangs outside of the arena.
  fn chain(&mut self) {
    let door = self.pose(TallyGroup::Door);
    let light = self.lights[0];
    let shade = SHADE_Z as f32;
    for quad in tally_chain(&door) {
      self.quad(quad.corners, quad.uv(), PAINT_TILE, light, shade);
    }
  }

  /// Records the bubbles of gate 4, on the side of the eye.
  fn bubbles(&mut self) {
    let z = if self.eye.z > 0.0 {
      BUBBLE_DEPTH
    } else {
      -BUBBLE_DEPTH
    };
    let spot = BUBBLE_SPOTS[usize::from(self.shine.is_red())];
    for (group, [x, y], side) in tally_bubbles(self.time) {
      let pose = self.pose(group);
      if y + pose.from.y > OPENING[3] {
        continue;
      }
      let half = side * 0.5;
      let at = [(-half, half), (half, half), (half, -half), (-half, -half)];
      let corners = at
        .map(|(dx, dy)| pose.point(Vec3::new(x + dx, y + dy, z)));
      self.painted(&TallyQuad { corners, spot });
    }
  }

  /// Records the light in the cut of gate 5 while it is open.
  fn cut(&mut self) {
    let gap = self.track(TallyTrack::Leaf);
    let sheet = self.track(TallyTrack::Sheet);
    for quad in tally_cut(gap, sheet, self.shine.is_red()) {
      self.painted(&quad);
    }
  }

  /// The colour of the light that is added, at the brightness `light`.
  fn halo(&self, light: f32) -> [f32; 3] {
    let look = if self.shine.is_red() {
      TallyLook::Wave
    } else {
      TallyLook::Calm
    };
    let light = light * self.brightness(look) / 255.0;
    let ink = self.shine.ink();
    [ink.r, ink.g, ink.b].map(|part| f32::from(part) * light)
  }

  /// Adds the skirts of light round the marks, on the side of the eye.
  fn skirts(&mut self) {
    let halos = tally_halos(self.sight.level);
    for halos in
      halos.chunk_by(|a, b| (a.group, a.stroke) == (b.group, b.stroke))
    {
      let TallyHalo { group, stroke, .. } = halos[0];
      let pose = self.pose(group);
      let depth = if self.sight.level == 5 && stroke != CUT_PLACE {
        SKIRT_UNDER
      } else {
        SKIRT_DEPTH
      };
      let eye = pose.taken_back(self.eye);
      if eye.z.abs() <= depth {
        continue;
      }
      let z = depth.copysign(eye.z);
      let (x, y) = (pose.from.x, pose.from.y);
      let left = self.left_of(stroke, (x, y));
      let ink = self.halo(self.shine.skirt(stroke) * left);
      if ink == [0.0; 3] {
        continue;
      }
      let [left, top, right, bottom] = OPENING;
      let area = [left - x, top - y, right - x, bottom - y];
      for halo in halos {
        let place = |[x, y]: [f64; 2]| pose.point(Vec3::new(x, y, z));
        if !group.slides(self.sight.level) {
          self.light(halo.corners, place, ink);
          continue;
        }
        for part in halo.within(area) {
          self.light(part.corners, place, ink);
        }
      }
    }
  }

  /// How much of its light the stroke number `stroke` still gives when it
  /// has gone `x` to the right and `y` down. In gates 3 and 4 the strokes go
  /// into the stone and the floor whole, and there is no light without them.
  fn left_of(&self, stroke: usize, (x, y): (f64, f64)) -> f32 {
    if !matches!(self.sight.level, 3 | 4) {
      return 1.0;
    }
    let [left, top, right, bottom] = stroke_area(self.sight.level, stroke);
    let (wide, high) = (2.0 * HALF_WIDE * BLOCK, HIGH * BLOCK);
    let across = (right + x).min(wide) - (left + x).max(0.0);
    let down = (bottom + y).min(high) - (top + y).max(0.0);
    let part = across.max(0.0) / (right - left) * down.max(0.0)
      / (bottom - top);
    (part * LAST_PART).min(1.0) as f32
  }

  /// Adds the light on the floor, on both sides of the gate.
  fn floor(&mut self) {
    let ink = self.halo(self.shine.floor());
    let y = HIGH * BLOCK - FLOOR_OVER;
    if ink == [0.0; 3] || self.eye.y >= y {
      return;
    }
    for side in [1.0, -1.0] {
      let place = |[x, z]: [f64; 2]| Vec3::new(x, y, side * z);
      for corners in tally_floor() {
        self.light(corners, place, ink);
      }
    }
  }

  /// Adds a triangle of light with the colour `ink`, whose corners `place`
  /// puts into the art.
  fn light(
    &mut self,
    corners: [HaloCorner; 3],
    place: impl Fn([f64; 2]) -> Vec3,
    ink: [f32; 3],
  ) {
    let places = corners.map(|(at, _)| self.world(place(at)));
    let lights = corners.map(|(_, part)| ink.map(|light| light * part));
    self.glow.push(places, lights);
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  use std::sync::LazyLock;

  use haiku_content::Content;
  use haiku_core::{
    tally_of, Direction, Drift, Rgb, Rng, TallyLight, TallyMove,
    TALLY_COUNT_STEP,
  };
  use haiku_items::BlockEntities;
  use haiku_mobs::EntityStore;
  use haiku_player::{GameMode, Player};
  use haiku_world::World;

  use crate::camera::Camera;
  use crate::framebuffer::Framebuffer;
  use crate::glint_art::GlintArt;
  use crate::light_map::LightMap;
  use crate::renderer::half_tangents;
  use crate::tally_art::tally_art;
  use crate::tally_tiles::{TallyTiles, TALLY_TILES};
  use crate::textured_draw::draw_textured;
  use crate::textured_triangle::TexturedTriangle;
  use crate::world_glint::WorldGlint;

  /// The sheet, which all these tests share.
  static ATLAS: LazyLock<TextureAtlas> =
    LazyLock::new(|| TextureAtlas::build(Content::get()));

  /// The middle cell of the lowest row of the gate of the tests.
  const FOOT: BlockPos = BlockPos::new(100, 40, -60);

  /// Gate `level`, shut and awake, with its arena to the north.
  fn shut(level: u8) -> TallySight {
    TallySight {
      foot: FOOT,
      arena: Direction::North,
      level,
      moves: TallyMove::Shut,
      ticks: (0.0, 0.0),
      light: TallyLight::Awake,
      whole: true,
    }
  }

  /// The same gate `tick` ticks into `moves`.
  fn moved(level: u8, moves: TallyMove, tick: f32) -> TallySight {
    TallySight {
      moves,
      ticks: (tick, tick),
      ..shut(level)
    }
  }

  /// The way towards `side`, a block long.
  fn way(side: Direction) -> Vec3 {
    let (x, y, z) = side.offset();
    Vec3::new(f64::from(x), f64::from(y), f64::from(z))
  }

  /// A place `out` blocks before the gate, outside the arena, `beside` to
  /// the right and `up` over the floor.
  fn before(sight: &TallySight, out: f64, beside: f64, up: f64) -> Vec3 {
    let right = way(sight.arena).cross(Vec3::new(0.0, 1.0, 0.0));
    let up = Vec3::new(0.0, up, 0.0);
    foot_of(sight) - way(sight.arena) * out + right * beside + up
  }

  /// What a frame records of `sights` for `cam`, and what it adds.
  fn recorded(
    sights: &[TallySight],
    cam: &Camera,
  ) -> (TexturedBatch, GlowBatch) {
    let c = Content::get();
    let world = World::new(0, Rng::new(1), c);
    let feet = Vec3::new(1.5, 70.0, 1.5);
    let scene = Scene {
      world: &world,
      player: &Player::new(feet, GameMode::Survival, c),
      entities: &EntityStore::new(c),
      block_entities: &BlockEntities::new(),
      partial_tick: 1.0,
      look: None,
      target: None,
      show_hitboxes: false,
      show_chunk_borders: false,
      hide_hand: false,
      seconds: 0.0,
      portal: 0.0,
      ships: &[],
      gates: &[],
      tallies: sights,
      eye_drift: Drift::NONE,
      veil: None,
      sight: None,
    };
    let view = ViewFrustum::new(cam, half_tangents(cam, SIDE, SIDE));
    let mut batch = TexturedBatch::new();
    let mut glow = GlowBatch::new();
    let batches = (&mut batch, &mut glow);
    push_tally_gates(batches, &scene, &ATLAS, &view);
    (batch, glow)
  }

  /// The side of the frames of these tests in pixels: odd, so that there is
  /// a pixel in the middle.
  const SIDE: u32 = 129;

  /// A camera at `eye` that looks level towards `side`.
  fn camera(eye: Vec3, side: Direction) -> Camera {
    let yaw = match side {
      Direction::South => 0.0,
      Direction::West => 90.0,
      Direction::North => 180.0,
      Direction::East => 270.0,
      Direction::Up | Direction::Down => panic!("not level: {side:?}"),
    };
    Camera {
      eye,
      yaw,
      pitch: 0.0,
      roll: 0.0,
      fov_y_degrees: 90.0,
      near: 0.05,
      far: 512.0,
    }
  }

  /// What is recorded of one gate for an eye a few blocks before it.
  fn drawn(sight: &TallySight) -> (TexturedBatch, GlowBatch) {
    let eye = before(sight, 4.5, 0.4, 1.6);
    recorded(&[*sight], &camera(eye, sight.arena))
  }

  /// The number of the tile of `tri` among those of the gates.
  fn number(tri: &TexturedTriangle) -> u32 {
    let first = ATLAS.tally_tile(0).index() as u32;
    let number = tri.tile - first;
    assert!((number as usize) < TALLY_TILES, "a tile of the gates");
    number
  }

  /// The place in the art of the point `at` in the world, for a gate with
  /// its arena to the north.
  fn in_art(at: Vec3) -> [f64; 3] {
    let off = (at - foot_of(&shut(1))) * BLOCK;
    [off.x + 48.0, 128.0 - off.y, off.z]
  }

  /// The numbers of the tiles of each look, and of the dull pictures at
  /// `None`, by the group that they belong to.
  fn tiles_of(
    level: u8,
    look: Option<TallyLook>,
    wanted: impl Fn(TallyGroup) -> bool,
  ) -> Vec<u32> {
    let layer = look.map_or(0, |look| look.index() + 1);
    let tiles = TallyTiles::make();
    let parts = &tally_art(level).parts;
    let pieces = parts.iter().zip(&tiles.numbers[usize::from(level) - 1]);
    pieces
      .filter(|(part, _)| wanted(part.group))
      .flat_map(|(_, pieces)| pieces.iter().filter_map(move |p| p[layer]))
      .collect()
  }

  /// The area of the quads of `batch` whose tile is among `tiles`, in
  /// square texels.
  fn area(batch: &TexturedBatch, tiles: &[u32]) -> f64 {
    let shown =
      batch.triangles().iter().filter(|tri| tiles.contains(&number(tri)));
    let half = shown.map(|tri| {
      let [a, b, c] = tri.corners;
      (b - a).cross(c - a).length() * 0.5
    });
    half.sum::<f64>() * BLOCK * BLOCK
  }

  #[test]
  fn r696_what_shines_lies_in_the_very_corners_of_the_picture() {
    // Both ways of drawing keep the first of two faces at one depth, so what
    // shines is recorded first, with the corners of the face under it.
    for level in 1..=5 {
      let (batch, _) = drawn(&shut(level));
      let calm = tiles_of(level, Some(TallyLook::Calm), |_| true);
      let dull = tiles_of(level, None, |_| true);
      let quads: Vec<&[TexturedTriangle]> =
        batch.triangles().chunks(2).collect();
      let mut met = 0;
      for (at, quad) in quads.iter().enumerate() {
        let of = number(&quad[0]);
        assert_eq!(number(&quad[1]), of);
        if !calm.contains(&of) {
          let lit = quad[0].block_light;
          assert!(lit == 0.0 || of == PAINT_TILE, "a dark place");
          continue;
        }
        let light = (quad[0].block_light, quad[0].sky_light);
        assert_eq!(light, FULL_LIGHT);
        met += 1;
        // Nothing is under a face that shines all over. Under any other one
        // lies its own dull picture.
        if let Some(under) = quads.get(at + 1) {
          if dull.contains(&number(&under[0])) {
            let same = under[0].corners == quad[0].corners;
            assert!(!same || under[0].uv == quad[0].uv);
          }
        }
      }
      assert!(met > 0, "gate {level} shines");
      // In a fight all of it is red.
      let wave = TallySight {
        light: TallyLight::Wave,
        ..shut(level)
      };
      let (batch, _) = drawn(&wave);
      let red = tiles_of(level, Some(TallyLook::Wave), |_| true);
      assert!(area(&batch, &red) > 0.0);
      assert_eq!(area(&batch, &calm), 0.0, "gate {level}");
    }
  }

  #[test]
  fn r696_only_what_looks_at_the_eye_is_recorded_and_it_is_not_much() {
    for level in 1..=5 {
      for moves in [TallyMove::Shut, TallyMove::Open] {
        let whole = moved(level, moves, 0.0);
        let far = TallySight {
          whole: false,
          ..whole
        };
        let quads = |sight: &TallySight| {
          drawn(sight).0.triangles().len() / 2
        };
        let (near, plain) = (quads(&whole), quads(&far));
        assert!((40..=750).contains(&near), "{level} {moves:?}: {near}");
        assert!(plain <= 130, "{level} {moves:?}: {plain}");
        assert!(plain < near, "a gate far away has no edges");
      }
    }
    // One who turns his back to a gate records nothing of it.
    let sight = shut(3);
    let eye = before(&sight, 4.5, 0.0, 1.6);
    let away = camera(eye, sight.arena.opposite());
    let (batch, glow) = recorded(&[sight], &away);
    assert!(batch.triangles().is_empty() && glow.is_empty());
  }

  #[test]
  fn r696_a_gate_never_leaves_the_box_that_the_view_is_asked_for() {
    let (beside, under, over) = REACH;
    for level in 1..=5 {
      for (moves, tick) in [
        (TallyMove::Shut, 0.0),
        (TallyMove::Opening, 5.0),
        (TallyMove::Opening, 9.0),
        (TallyMove::Opening, 11.0),
        (TallyMove::Slam, 3.0),
        (TallyMove::Open, 0.0),
      ] {
        let sight = moved(level, moves, tick);
        let (batch, glow) = drawn(&sight);
        let shown = batch.triangles().iter().map(|tri| tri.corners);
        let added = glow.triangles().iter().map(|tri| tri.corners);
        for at in shown.chain(added).flatten() {
          let off = at - foot_of(&sight);
          let within = off.x.abs() <= beside
            && off.z.abs() <= beside
            && (-under..=over).contains(&off.y);
          assert!(within, "{level}, {moves:?} {tick}: {off:?}");
        }
      }
    }
  }

  #[test]
  fn r696_what_goes_aside_leaves_the_opening_free() {
    let gap = 1e-6;
    for level in 3..=5 {
      let open = moved(level, TallyMove::Open, 0.0);
      let moving = |group: TallyGroup| group.slides(level);
      // Texel by texel: the squares of gate 5 reach over the cut into the
      // opening, but are clear there.
      let parts = tally_art(level).parts.iter();
      for part in parts.filter(|part| moving(part.group)) {
        let pose = tally_pose(&open, part.group, 1.0, (0.0, 0.0));
        let (wide, high) = (part.wide as i32, part.high as i32);
        for at in 0..wide * high {
          let (column, row) = (at % wide, at / wide);
          if part.ink(column, row).is_none() {
            continue;
          }
          for corner in 0..4 {
            let x = f64::from(part.x + column + corner % 2);
            let y = f64::from(part.y + row + corner / 2);
            let Vec3 { x, y, .. } = pose.point(Vec3::new(x, y, 0.0));
            let aside = x <= gap || x >= 96.0 - gap;
            let over = y <= gap || y >= 128.0 - gap;
            assert!(aside || over, "{level}: {x}, {y} is in the way");
          }
        }
      }
      // Nor does what is recorded go on deep into the stone.
      let (batch, _) = drawn(&open);
      let mut tiles = tiles_of(level, None, moving);
      for look in TallyLook::ALL {
        tiles.extend(tiles_of(level, Some(look), moving));
      }
      for tri in batch.triangles() {
        if !tiles.contains(&number(tri)) {
          continue;
        }
        for [x, y, _] in tri.corners.map(in_art) {
          assert!((-2.0 - gap..=98.0 + gap).contains(&x), "{x}");
          assert!((-2.0 - gap..=130.0 + gap).contains(&y), "{y}");
        }
      }
    }
  }

  #[test]
  fn r696_the_strokes_take_light_step_by_step_until_all_are_lit() {
    for level in 1..=5_u8 {
      let calm = tiles_of(level, Some(TallyLook::Calm), |_| true);
      let rest = tiles_of(level, Some(TallyLook::Rest), |_| true);
      let shown = |light: TallyLight| {
        let sight = TallySight {
          light,
          ..shut(level)
        };
        let (batch, _) = drawn(&sight);
        (area(&batch, &calm), area(&batch, &rest))
      };
      let asleep = shown(TallyLight::Rest);
      assert_eq!(asleep.0, 0.0, "gate {level} sleeps");
      assert!(asleep.1 > 0.0, "and its marks are seen");
      let fills = tally_of(TALLY_COUNT_STEP, level) - 1;
      let mut last = 0.0;
      for lit in 0..level {
        for tick in 1..=fills {
          let ticks = tick as f32;
          let (now, under) = shown(TallyLight::Count { lit, ticks });
          assert!(now > last, "{level}: {lit}, {tick}: {now}");
          let done = lit + 1 == level && tick == fills;
          assert!(under > 0.0 || done, "{level}: the others sleep on");
          last = now;
        }
      }
      let awake = shown(TallyLight::Awake);
      assert_eq!(awake.1, 0.0, "nothing of gate {level} sleeps on");
    }
  }

  #[test]
  fn r696_the_cut_runs_the_same_way_whatever_the_side_of_the_arena() {
    let light = LightMap::build(1.0, Rgb::from_hex(0xFF_FF_FF), 0.5);
    let picture = |sight: &TallySight| {
      // In the middle of the picture is the middle of the marks.
      let eye = before(sight, 4.0, 0.0, 2.0);
      let cam = camera(eye, sight.arena);
      let (batch, _) = recorded(&[*sight], &cam);
      let mut frame = Framebuffer::new(SIDE, SIDE);
      frame.clear(Rgb::from_hex(0));
      draw_textured(
        &mut frame,
        &cam,
        &ATLAS,
        &light,
        Rgb::from_hex(0),
        &batch,
        &WorldGlint::at(&GlintArt::default(), 0.0),
      );
      move |right: i32, up: i32| {
        let middle = SIDE as i32 / 2;
        let row = (middle - up) * SIDE as i32;
        let pixel = frame.color[(row + middle + right) as usize];
        [16, 8, 0].map(|shift| (pixel >> shift) & 0xFF)
      }
    };
    for arena in Direction::HORIZONTAL {
      let calm = TallySight { arena, ..shut(5) };
      let shown = picture(&calm);
      let white = |at: (i32, i32)| shown(at.0, at.1)[2] >= 0xC0;
      assert!(white((0, 0)), "{arena:?}: the middle of the cut");
      assert!(white((5, 5)) && white((-5, -5)), "{arena:?}: it goes up");
      // To the other side stand two of the strokes, which are gold.
      for at in [(-5, 5), (5, -5)] {
        let [red, _, blue] = shown(at.0, at.1);
        assert!(red >= 0xC0 && blue <= 0xA0, "{arena:?}: {red}, {blue}");
      }
      let wave = TallySight {
        light: TallyLight::Wave,
        ..calm
      };
      let [red, green, _] = picture(&wave)(-5, 5);
      assert!(red >= 0x80 && green <= 0x80, "{arena:?}: {red}, {green}");
    }
  }

  #[test]
  fn r696_the_door_swings_to_the_left_of_one_who_comes() {
    for arena in Direction::HORIZONTAL {
      let open = TallySight {
        arena,
        ..moved(1, TallyMove::Open, 0.0)
      };
      let (batch, _) = drawn(&open);
      let look = way(arena);
      let right = look.cross(Vec3::new(0.0, 1.0, 0.0));
      let corners = batch.triangles().iter().flat_map(|tri| tri.corners);
      let mut out = 0;
      for at in corners.map(|corner| corner - foot_of(&open)) {
        if at.dot(look) < -1.0 {
          assert!(at.dot(right) < -1.0, "{arena:?}: {at:?}");
          out += 1;
        }
      }
      assert!(out > 100, "{arena:?}: it stands in the room");
    }
  }

  #[test]
  fn r696_the_light_round_the_marks_goes_with_them() {
    let light_of = |sight: &TallySight| {
      let (_, glow) = drawn(sight);
      let lights = glow.triangles().iter().flat_map(|tri| tri.light);
      lights.flatten().fold(0.0_f32, f32::max)
    };
    let asleep = |level: u8| TallySight {
      light: TallyLight::Rest,
      ..shut(level)
    };
    assert_eq!(light_of(&asleep(1)), 0.0, "chalk does not shine");
    for level in 2..=5 {
      let (rest, awake) = (light_of(&asleep(level)), light_of(&shut(level)));
      assert!(rest > 0.0 && awake > 2.0 * rest, "{level}: {rest}, {awake}");
    }
    // The marks are white for a moment when a fight is won.
    let won = TallySight {
      light: TallyLight::Won(2.0),
      ..moved(3, TallyMove::Won, 2.0)
    };
    assert_eq!(light_of(&won), 0.75);
    // A stroke that has gone into the stone gives no light any more: only
    // that on the floor is left.
    let (_, glow) = drawn(&moved(4, TallyMove::Open, 0.0));
    let floor = 128.0 - FLOOR_OVER;
    for at in glow.triangles().iter().flat_map(|tri| tri.corners) {
      assert!((in_art(at)[1] - floor).abs() < 1e-6, "{at:?}");
    }
    assert!(!glow.is_empty(), "the frame shines on");
  }

  #[test]
  fn r696_the_helm_blinks_now_and_then_and_the_pupil_follows() {
    let shut_at: Vec<i32> =
      (0..60_000).filter(|&tick| blinks(FOOT, f64::from(tick))).collect();
    let begins: Vec<i32> = shut_at
      .iter()
      .copied()
      .filter(|tick| !blinks(FOOT, f64::from(tick - 1)))
      .collect();
    let gaps: Vec<i32> =
      begins.windows(2).map(|two| two[1] - two[0]).collect();
    assert!(gaps.iter().all(|gap| (90..=160).contains(gap)), "{gaps:?}");
    let (least, most) = (gaps.iter().min(), gaps.iter().max());
    assert!(least < Some(&105) && most > Some(&145), "{least:?}, {most:?}");
    assert!(shut_at.len() >= begins.len() * 3 - 3);
    // In the middle it looks ahead, and near by down as well.
    assert_eq!(gaze_at(Vec3::new(48.0, 76.0, 400.0)), (0.0, 0.0));
    assert_eq!(gaze_at(Vec3::new(200.0, 76.0, -400.0)), (2.0, 0.0));
    assert_eq!(gaze_at(Vec3::new(36.0, 76.0, 100.0)), (-1.0, 1.0));
    let mut lamps = (0..2000).map(|tick| lamps_at(f64::from(tick)));
    assert!(lamps.all(|lamp| (0.83..=1.01).contains(&lamp)));
  }
}
