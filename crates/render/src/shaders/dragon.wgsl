// Dragon: she herself (R649, docs/dragon_design.md, 23). One mesh in the
// rest pose, bent by the joints of the frame (dragon_joints.rs). In phase
// one it has the skin of an animal, in phase two that of a glass with a
// night in it, and `look.night.x` says how far the one has gone over into
// the other. Every picture on her is worked out here: she has no texture.
//
// Every length here is in blocks of the model, in which the mesh is made.
// She is 2.5 times as large (R700, DragonFrame::GROWN): the axes of the
// joints are so long, and `look.time.y` says so.
//
// Three draws: `vs_main` with `fs_solid` for what is solid, `vs_inner` with
// `fs_inner` for bones and heart, which shine through her, and `vs_main`
// with `fs_veil` for the curtains of light. The last two are laid over the
// picture as light: what is there keeps the share 1 - light of itself.

struct Frame {
  view: mat4x4<f32>,
  proj: mat4x4<f32>,
  fog_colour: vec4<f32>,
  fog_ramp: vec4<f32>,
  fog_flags: vec4<f32>,
  fade_colour: vec4<f32>,
  // What the fog of the dream takes the colour of the sky from (R617).
  sky_zenith: vec4<f32>,
  sky_glow: vec4<f32>,
  // The eye on the map of the clouds, east and south in cells, its height
  // over their underside in blocks, and how open the sky is over it (R710).
  map_eye: vec4<f32>,
};

// DragonLook::to_bytes writes it.
struct Look {
  // Four rows for each joint: its origin from the eye, one block of the
  // model to its left, one up, one ahead.
  joints: array<vec4<f32>, 516>,
  // How far each kind of shift has gone (DragonSlot), 0 to 1.
  shifts: array<vec4<f32>, 2>,
  // Her heart from the eye, and how bright it shines.
  heart: vec4<f32>,
  // How far the night has come over her, how white she is, how bright her
  // wounds light up, and how far her breast stands open, all 0 to 1.
  night: vec4<f32>,
  // The light on her, and half the width of the slit of her pupils.
  light: vec4<f32>,
  // The clock of the lights in seconds, which begins anew after CLOCK
  // seconds, and how long a block of the model is drawn: 2.5, and less when
  // she is drawn nearer than she is.
  time: vec4<f32>,
};

@group(0) @binding(0) var<uniform> frame: Frame;
// The evening. sky_constants.rs writes the figures of the look before this
// text, and twilight.wgsl stands before it too. While the sky is plain
// nothing asks for them (R710, R713).
@group(0) @binding(1) var<uniform> twilight: Twilight;
@group(1) @binding(0) var<uniform> look: Look;

// One point of the mesh (DragonPoint::push_bytes).
struct PointIn {
  // Its place on its joint, and how far it is from her heart.
  @location(0) place: vec4<f32>,
  // Its normal, and its share of the way to the next joint.
  @location(1) normal: vec4<f32>,
  // The way along the body, and one number more.
  @location(2) way: vec4<f32>,
  @location(3) uv: vec2<f32>,
  @location(4) shift: vec3<f32>,
  @location(5) turn: vec3<f32>,
  @location(6) colour: vec4<f32>,
  // The joint, the kind, the slot of the shift, and nothing.
  @location(7) marks: vec4<u32>,
};

struct PointOut {
  @builtin(position) clip: vec4<f32>,
  @location(0) rel: vec3<f32>,
  @location(1) normal: vec3<f32>,
  @location(2) way: vec3<f32>,
  @location(3) uv: vec2<f32>,
  @location(4) colour: vec3<f32>,
  // The one number more, and how far it is from her heart.
  @location(5) numbers: vec2<f32>,
  @location(6) @interpolate(flat) kind: u32,
};

// The last joint.
const LAST_JOINT: u32 = 128u;

// The kinds of points (DragonKind). What has none here is skin, 1, or bone,
// 8.
const BODY: u32 = 0u;
const HORN: u32 = 2u;
const EYE: u32 = 3u;
const MOUTH: u32 = 4u;
const WEB: u32 = 5u;
const HEART: u32 = 6u;
const FLAKE: u32 = 7u;
const VEIL: u32 = 9u;
const WALL: u32 = 10u;

const PI: f32 = 3.14159265;

// The seconds after which everything that moves here is where it began:
// 100 times WAVES, 700 waves of light, and 640 cells of noise.
// (CLOCK in dragon_look.rs.)
const WAVES: f32 = 6.5;

// The cells of noise that a curtain goes on in a second: 64 in 65.
const FLOWS: f32 = 0.98461538;

// How far the light that runs along her goes in a second, and the blocks
// from one wave of it to the next.
const RUNS: f32 = 7.0;
const APART: f32 = 6.5;

// The farthest point of her from her heart by the way through her body, and
// the blocks over which the night comes over a place.
const FARTHEST: f32 = 19.0;
const FRONT: f32 = 3.0;

// How much nearer to the eye than it is the heart is tested, in blocks:
// through the skin before it, on the same line of sight. A bone has its own
// measure (`extra`).
const HEART_PULL: f32 = 3.2;

// The least distance to which they are pulled.
const LEAST_DEPTH: f32 = 0.06;

// The measure round the body for each radian (ROUND in
// dragon_body_mesh.rs), and where the breast parts: along the body, and half
// of the width and of the length of what stands open.
const TURN: f32 = 0.75;
const BREAST: f32 = 7.455;
const OPENS: vec2<f32> = vec2<f32>(1.02, 1.25);

// The blocks from her middle to her skin at the breast.
const GIRTH: f32 = 1.15;

const TEAL: vec3<f32> = vec3<f32>(0.10, 0.95, 0.80);
const BLUE: vec3<f32> = vec3<f32>(0.22, 0.45, 1.00);
const VIOLET: vec3<f32> = vec3<f32>(0.62, 0.30, 1.00);
const ROSE: vec3<f32> = vec3<f32>(1.00, 0.16, 0.72);
const FROST: vec3<f32> = vec3<f32>(0.62, 0.90, 1.00);
// The light out of her wounds.
const WOUND: vec3<f32> = vec3<f32>(1.00, 0.42, 0.85);
// The way to the one soft light, which is 1 long.
const KEY: vec3<f32> = vec3<f32>(0.352208, 0.754732, 0.553470);

// --------------------------------------------------------------------------
// Points
// --------------------------------------------------------------------------

// How far the night has come over a place so far from her heart.
fn night_at(far: f32) -> f32 {
  let reach = look.night.x * (FARTHEST + FRONT);
  return clamp((reach - far) / FRONT, 0.0, 1.0);
}

// One of the four rows of a joint.
fn joint_row(joint: u32, row: u32) -> vec3<f32> {
  return look.joints[joint * 4u + row].xyz;
}

// The same row on the way from a joint to the next one.
fn row_between(joint: u32, row: u32, share: f32) -> vec3<f32> {
  let next = min(joint + 1u, LAST_JOINT);
  return mix(joint_row(joint, row), joint_row(next, row), share);
}

// Where a point is and which way it looks, by the joints of the frame.
fn bent(point: PointIn) -> PointOut {
  let slot = point.marks.z;
  let kind = point.marks.y;
  let much = look.shifts[slot / 4u][slot % 4u];
  let clock = look.time.x;
  var place = point.place.xyz + point.shift * much;
  if (kind == VEIL && point.way.w < 1.5) {
    // The end of a curtain waves.
    let over = max(point.uv.y - 0.8, 0.0);
    let turn = clock * 2.0 * PI / WAVES;
    let slow = 0.9 * sin(point.uv.x * 0.65 + point.uv.y * 7.0 - turn);
    let fast = 0.6 * sin(point.uv.x * 1.58 - point.uv.y * 9.0 + 2.0 * turn);
    place.y = place.y + over * (slow + fast);
  }
  if (kind == FLAKE) {
    // A loose scale goes away from her, over and over. It grows as it comes
    // off and is gone at the end. Where the night has not come is none.
    let rise = fract(point.way.w + clock / WAVES);
    let grown = min(rise * 6.0, 1.0) * pow(1.0 - rise, 0.6);
    let size = grown * night_at(point.place.w);
    place = point.place.xyz + point.shift * rise + point.way.xyz * size;
  }
  let share = point.normal.w;
  let joint = point.marks.x;
  let origin = row_between(joint, 0u, share);
  let left = row_between(joint, 1u, share);
  let up = row_between(joint, 2u, share);
  let ahead = row_between(joint, 3u, share);
  let normal = point.normal.xyz + point.turn * much;
  let rel = origin + left * place.x + up * place.y + ahead * place.z;
  var out: PointOut;
  out.clip = frame.proj * (frame.view * vec4<f32>(rel, 1.0));
  out.rel = rel;
  out.normal = left * normal.x + up * normal.y + ahead * normal.z;
  out.way = left * point.way.x + up * point.way.y + ahead * point.way.z;
  out.uv = point.uv;
  out.colour = point.colour.rgb;
  out.numbers = vec2<f32>(point.way.w, point.place.w);
  out.kind = kind;
  return out;
}

@vertex
fn vs_main(point: PointIn) -> PointOut {
  return bent(point);
}

// The same, but tested against the depth as if it lay nearer, on the same
// line of sight. Depth is reversed: near / distance.
@vertex
fn vs_inner(point: PointIn) -> PointOut {
  var out = bent(point);
  var pull = out.numbers.x;
  if (out.kind == HEART) {
    pull = HEART_PULL;
  }
  let far = out.clip.w;
  let nearer = max(far - pull * look.time.y, LEAST_DEPTH);
  out.clip.z = out.clip.z * far / nearer;
  return out;
}

// --------------------------------------------------------------------------
// Noise
// --------------------------------------------------------------------------

// A number from 0 to 1 for three whole numbers (dragon_numbers.rs).
fn hashed(cell: vec3<i32>, seed: u32) -> f32 {
  let odd = vec3<u32>(0x8da6b343u, 0xd8163841u, 0xcb1ab31fu);
  let part = bitcast<vec3<u32>>(cell) * odd;
  var bits = part.x ^ part.y ^ part.z ^ (seed * 0x9e3779b9u);
  bits = (bits ^ (bits >> 15u)) * 0x2c1b3c6du;
  bits = (bits ^ (bits >> 12u)) * 0x297a2d39u;
  bits = bits ^ (bits >> 15u);
  return f32(bits >> 8u) / 16777216.0;
}

// Soft noise from 0 to 1 over a plane. It repeats after 256 cells to the
// one side and after 64 to the other.
fn noise(at: vec2<f32>, seed: u32) -> f32 {
  let low = floor(at);
  let part = at - low;
  let ease = part * part * (vec2<f32>(3.0) - 2.0 * part);
  let edge = vec2<i32>(255, 63);
  let cell = vec2<i32>(low);
  let next = (cell + vec2<i32>(1)) & edge;
  let here = cell & edge;
  let a = hashed(vec3<i32>(here.x, here.y, 0), seed);
  let b = hashed(vec3<i32>(next.x, here.y, 0), seed);
  let c = hashed(vec3<i32>(here.x, next.y, 0), seed);
  let d = hashed(vec3<i32>(next.x, next.y, 0), seed);
  return mix(mix(a, b, ease.x), mix(c, d, ease.x), ease.y);
}

// The same in space, with no end to it.
fn noise_in(at: vec3<f32>, seed: u32) -> f32 {
  let low = floor(at);
  let part = at - low;
  let ease = part * part * (vec3<f32>(3.0) - 2.0 * part);
  let cell = vec3<i32>(low);
  var sum = array<f32, 2>(0.0, 0.0);
  for (var k: i32 = 0; k < 2; k = k + 1) {
    let a = hashed(cell + vec3<i32>(0, 0, k), seed);
    let b = hashed(cell + vec3<i32>(1, 0, k), seed);
    let c = hashed(cell + vec3<i32>(0, 1, k), seed);
    let d = hashed(cell + vec3<i32>(1, 1, k), seed);
    sum[k] = mix(mix(a, b, ease.x), mix(c, d, ease.x), ease.y);
  }
  return mix(sum[0], sum[1], ease.z);
}

// --------------------------------------------------------------------------
// What lies under a pixel
// --------------------------------------------------------------------------

struct Spot {
  // Both 1 long: out of the skin toward the eye, and to the eye.
  normal: vec3<f32>,
  view: vec3<f32>,
  way: vec3<f32>,
  rel: vec3<f32>,
  uv: vec2<f32>,
  colour: vec3<f32>,
  extra: f32,
  // How far from her heart it is: by the way through her, and straight.
  far: f32,
  straight: f32,
  // How long a pixel is on her, in the measures of `uv`.
  grain: f32,
  kind: u32,
  // Whether one sees the skin from within her.
  inside: bool,
};

// `v` made 1 long, or nearly nothing when it is nothing.
fn unit(v: vec3<f32>) -> vec3<f32> {
  return v / max(length(v), 1e-6);
}

// What `in` tells of its pixel, on which a length of `grain` lies.
fn spot_at(in: PointOut, grain: f32) -> Spot {
  var spot: Spot;
  let normal = unit(in.normal);
  spot.view = -unit(in.rel);
  spot.inside = dot(normal, spot.view) < 0.0;
  spot.normal = select(normal, -normal, spot.inside);
  spot.way = unit(in.way);
  spot.rel = in.rel;
  spot.uv = in.uv;
  spot.colour = in.colour;
  spot.extra = in.numbers.x;
  spot.far = in.numbers.y;
  spot.straight = length(in.rel - look.heart.xyz) / look.time.y;
  spot.grain = max(grain, 1e-6);
  spot.kind = in.kind;
  return spot;
}

// The rest of `x` in steps of `span`, never below 0.
fn wrapped(x: f32, span: f32) -> f32 {
  return x - span * floor(x / span);
}

// A bell of height 1 over 0, `wide` broad.
fn bell(x: f32, wide: f32) -> f32 {
  let far = x / wide;
  return exp(-far * far);
}

// The light that runs away from the heart, over and over, at a place.
fn running(far: f32) -> f32 {
  let way = wrapped(far - look.time.x * RUNS, APART) - 3.2;
  return bell(way, 0.85);
}

// How much of a light is shown. The model adds up all lights and lays this
// curve over the sum; lights that are laid over each other so give the same.
fn shown(light: vec3<f32>) -> vec3<f32> {
  return vec3<f32>(1.0) - exp(-1.25 * light);
}

// --------------------------------------------------------------------------
// Scales
// --------------------------------------------------------------------------

// What the scales do to a place of the skin.
struct Scaled {
  // The normal, which they turn.
  normal: vec3<f32>,
  // How much of a seam between two of them is there, 0 to 1.
  seam: f32,
  // How much lighter or darker this one is, -0.5 to 0.5.
  tint: f32,
};

// The skin of `spot` with its scales, which bend its normal by `amount`.
// Where a scale is smaller than two pixels it is not seen. They are finer on
// her than the model has them, 0.08 and 0.055 in the place of 0.125 and
// 0.085: a large animal has more scales and not larger ones, and by them one
// sees how large she is (APPROX, R700).
fn scaled(spot: Spot, amount: f32) -> Scaled {
  let size = select(0.08, 0.055, spot.extra < -0.5);
  let seen = smoothstep(1.6, 4.5, size / spot.grain);
  let at = vec2<f32>(spot.uv.x * 0.8, spot.uv.y) / size;
  let cell = vec2<i32>(floor(at));
  var best = 9.0;
  var second = 9.0;
  var off = vec2<f32>(0.0);
  var chance = 0.5;
  for (var i: i32 = -1; i <= 1; i = i + 1) {
    for (var j: i32 = -1; j <= 1; j = j + 1) {
      let here = cell + vec2<i32>(i, j);
      let odd = f32(here.y & 1);
      let aside = hashed(vec3<i32>(here.x, here.y, 0), 2u);
      let along = hashed(vec3<i32>(here.x, here.y, 1), 2u);
      let middle = vec2<f32>(0.5 * odd + 0.5 * aside, 0.25 + 0.5 * along);
      let to = at - (vec2<f32>(here) + middle);
      let far = length(to);
      if (far < best) {
        second = best;
        best = far;
        off = to;
        chance = hashed(vec3<i32>(here.x, here.y, 2), 2u);
      } else {
        second = min(second, far);
      }
    }
  }
  let way = unit(spot.way - spot.normal * dot(spot.way, spot.normal));
  let side = cross(spot.normal, way);
  let round = way * (off.x * 1.1 + 0.15) + side * off.y;
  // Broad plates lie across the belly.
  let along = fract(spot.uv.x / 0.34);
  let plate = way * ((along - 0.35) * 0.8);
  let edge = bell(along - 0.98, 0.05) + bell(along + 0.02, 0.05);
  var belly = 0.0;
  if (spot.kind == BODY) {
    belly = smoothstep(0.35, 0.7, spot.extra);
  }
  let rim = (1.0 - smoothstep(0.02, 0.20, second - best)) * seen;
  let seam = mix(rim, edge * max(seen, 0.4), belly);
  let bend = mix(round, plate, belly) * (0.62 * seen * amount);
  var out: Scaled;
  out.normal = unit(spot.normal + bend);
  out.seam = clamp(seam, 0.0, 1.0);
  out.tint = (chance - 0.5) * seen * (1.0 - belly);
  return out;
}

// --------------------------------------------------------------------------
// Phase one: an animal
// --------------------------------------------------------------------------

// Sky from above, stone from below, and one soft light from ahead.
fn lit(
  normal: vec3<f32>,
  view: vec3<f32>,
  colour: vec3<f32>,
  shine: f32,
) -> vec3<f32> {
  let up = normal.y;
  let sky = vec3<f32>(0.310, 0.291, 0.446) * smoothstep(-1.0, 1.0, up);
  let stone = vec3<f32>(0.344, 0.328, 0.232) * smoothstep(-1.0, 1.0, -up);
  let key = max(dot(normal, KEY) * 0.8 + 0.2, 0.0);
  let sun = vec3<f32>(0.931, 0.884, 0.817) * key;
  let gleam = pow(max(dot(normal, unit(KEY + view)), 0.0), 26.0) * shine;
  let rim = pow(1.0 - clamp(dot(normal, view), 0.0, 1.0), 3.0);
  let edge = rim * 0.13 * smoothstep(-0.4, 0.8, up);
  return colour * (sky + stone + sun)
    + vec3<f32>(gleam)
    + vec3<f32>(0.62, 0.58, 1.00) * edge;
}

// The eye of an animal, with an upright slit.
fn amber(spot: Spot) -> vec3<f32> {
  let at = spot.uv;
  let r = length(at);
  let round = at / max(r, 0.01) * 3.0;
  let rays = noise(vec2<f32>(round.x + 9.0, round.y + r * 2.0 + 9.0), 1u);
  let light = vec3<f32>(0.95, 0.78, 0.25);
  let deep = vec3<f32>(0.80, 0.42, 0.06);
  var iris = mix(light, deep, smoothstep(0.15, 0.60, r));
  iris = iris * (0.72 + 0.5 * rays);
  let ring = vec3<f32>(0.12, 0.05, 0.02);
  iris = mix(iris, ring, smoothstep(0.52, 0.72, r));
  let tall = at.y / 0.56;
  let half_slit = look.light.w * sqrt(max(1.0 - tall * tall, 0.0));
  let slit = 1.0
    - smoothstep(half_slit * 0.75, half_slit + 0.015, abs(at.x));
  iris = mix(iris, vec3<f32>(0.01), slit);
  let above = max(dot(spot.normal, vec3<f32>(0.303, 0.808, 0.505)), 0.0);
  let gleam = max(dot(spot.normal, unit(KEY + spot.view)), 0.0);
  return iris * (0.55 + 0.6 * above) + vec3<f32>(pow(gleam, 160.0));
}

// The thin skin of a wing: fibres, veins, and light that comes through.
fn web(spot: Spot) -> vec3<f32> {
  let u = spot.uv.x;
  let v = spot.uv.y;
  let fade = smoothstep(1.5, 5.0, 0.22 / spot.grain);
  let fibre = abs(fract(u * 3.0 + 0.15 * sin(v * 2.0)) - 0.5) * 2.0;
  let fine = 1.0 - 0.22 * fade * (1.0 - smoothstep(0.0, 0.35, fibre));
  let wander = noise(vec2<f32>(v * 0.8, u * 0.2), 2u);
  let field = noise(vec2<f32>(u * 0.9 + 3.0 * wander, v * 1.5), 5u);
  let off = abs(field - 0.5);
  let dark = 1.0 - 0.45 * (1.0 - smoothstep(0.0, 0.05, off));
  let base = spot.colour * (fine * dark);
  let facing = 0.4 + 0.6 * abs(dot(spot.normal, spot.view));
  let through = base * vec3<f32>(1.045, 0.5225, 0.3025) * facing;
  // At the cry the light breaks through it.
  let vein = 1.0 - smoothstep(0.0, 0.10, off);
  let breaks = WOUND * (look.night.z * (0.22 + 0.7 * vein));
  return lit(spot.normal, spot.view, base, 0.05) * 0.75
    + through * 0.55
    + breaks;
}

// Her skin in phase one.
fn animal(spot: Spot) -> vec3<f32> {
  let glow = look.night.z;
  if (spot.kind == WEB) {
    return web(spot);
  }
  if (spot.kind == EYE) {
    return amber(spot);
  }
  if (spot.kind == MOUTH) {
    let throat = 1.0 - smoothstep(0.02, 0.62, spot.extra);
    return lit(spot.normal, spot.view, spot.colour, 0.10) * 0.55
      + ROSE * (throat * glow * 0.95);
  }
  if (spot.kind == HORN) {
    return lit(spot.normal, spot.view, spot.colour, 0.10);
  }
  let skin = scaled(spot, 1.0);
  let seams = WOUND * (skin.seam * glow * 1.1);
  if (spot.inside) {
    // Within the breast: flesh in the light of the heart.
    let facing = clamp(dot(skin.normal, spot.view), 0.0, 1.0);
    let warm = bell(spot.straight, 1.3) * 0.60 * look.heart.w;
    return vec3<f32>(0.20, 0.03, 0.05) * (0.35 + 0.65 * facing)
      + ROSE * warm
      + seams;
  }
  let base = spot.colour
    * (1.0 - 0.62 * skin.seam)
    * (1.0 + 0.45 * skin.tint);
  return lit(skin.normal, spot.view, base, 0.10) + seams;
}

// --------------------------------------------------------------------------
// Phase two: a night
// --------------------------------------------------------------------------

// Teal, blue, violet and back, as on the back of a beetle.
fn oil(x: f32) -> vec3<f32> {
  let at = fract(x) * 3.0;
  let first = mix(TEAL, BLUE, clamp(at, 0.0, 1.0));
  let then = mix(first, VIOLET, clamp(at - 1.0, 0.0, 1.0));
  return mix(then, TEAL, clamp(at - 2.0, 0.0, 1.0));
}

// The stars of one size toward `way`, of which `dim` is the brightness.
fn stars(way: vec3<f32>, fine: f32, seed: u32, dim: f32) -> vec3<f32> {
  let at = way * fine + vec3<f32>(200.0);
  let low = floor(at);
  let cell = vec3<i32>(low);
  let x = hashed(cell, seed + 1u);
  let y = hashed(cell, seed + 2u);
  let z = hashed(cell, seed + 3u);
  let middle = low + vec3<f32>(0.25) + 0.5 * vec3<f32>(x, y, z);
  let there = clamp((hashed(cell, seed) - 0.25) * 3.0, 0.0, 1.0) * 1.6;
  let cold = vec3<f32>(0.75, 0.85, 1.00);
  let warm = vec3<f32>(1.00, 0.85, 0.95);
  let colour = mix(cold, warm, hashed(cell, seed + 4u));
  return colour * (bell(length(at - middle), 0.13) * there * dim);
}

// The sky that is in her, toward `way`. It stands still while she moves.
fn heaven(way: vec3<f32>) -> vec3<f32> {
  let large = noise_in(way * 5.0 + vec3<f32>(20.0), 1u);
  let small = noise_in(way * 13.0 + vec3<f32>(40.0), 2u);
  let mist = smoothstep(0.45, 0.85, large * 0.6 + small * 0.4);
  let hue = noise_in(way * 4.0 + vec3<f32>(60.0), 3u);
  let colour = mix(VIOLET, TEAL, smoothstep(0.48, 0.85, hue));
  return colour * (mist * 0.30)
    + stars(way, 30.0, 32u, 1.0)
    + stars(way, 62.0, 40u, 0.7)
    + stars(way, 110.0, 48u, 0.45);
}

// Her skin in phase two, as a light.
fn glass(spot: Spot) -> vec3<f32> {
  let facing = clamp(dot(spot.normal, spot.view), 0.0, 1.0);
  let edge = 1.0 - facing;
  if (spot.kind == EYE) {
    let r = length(spot.uv);
    let white = vec3<f32>(1.0);
    return mix(white, FROST * 0.9, smoothstep(0.1, 0.75, r)) * 2.2;
  }
  if (spot.kind == MOUTH) {
    let throat = 1.0 - smoothstep(0.02, 0.62, spot.extra);
    return ROSE * ((throat * 0.95 + 0.05) * (0.45 + 0.55 * facing))
      + vec3<f32>(0.05, 0.015, 0.07);
  }
  if (spot.kind == FLAKE) {
    return FROST * (0.35 + 0.45 * edge);
  }
  if (spot.kind == WEB) {
    // It is light for a moment, before it is gone.
    return FROST * 0.8;
  }
  let hue = edge * 0.75 + spot.far * 0.035;
  if (spot.kind == HORN) {
    let grey = dot(spot.colour, vec3<f32>(1.0 / 3.0));
    let tip = spot.extra * spot.extra * spot.extra;
    return vec3<f32>(0.03, 0.03, 0.07)
      + oil(hue) * (0.55 * pow(edge, 1.3) + 0.12)
      + FROST * (tip * 0.9 + grey * grey * 0.55);
  }
  let skin = scaled(spot, 0.55);
  let toward = clamp(dot(skin.normal, spot.view), 0.0, 1.0);
  let near = bell(spot.straight, 2.4);
  let bend = unit(-spot.view - 0.30 * skin.normal);
  var light = vec3<f32>(0.012, 0.010, 0.035);
  light = light + heaven(bend) * (0.35 + 0.65 * toward);
  let rim = 0.95 * pow(edge, 2.4) + 0.07;
  light = light + oil(hue + 0.05 * skin.tint) * rim;
  // Light runs along the seams, and near the heart they are hers.
  let runs = mix(FROST, ROSE, clamp(near * 1.3, 0.0, 1.0));
  let bright = 0.16 + 0.85 * running(spot.far) + 0.9 * near;
  light = light + runs * (skin.seam * bright);
  // At the cry it breaks out of her.
  let hot = mix(FROST, WOUND, clamp(1.4 - spot.far * 0.12, 0.0, 1.0));
  light = light + hot * (look.night.z * (skin.seam * 1.1 + 0.10));
  let gleam = max(dot(skin.normal, unit(KEY + spot.view)), 0.0);
  light = light + vec3<f32>(0.8, 0.9, 1.0) * (pow(gleam, 40.0) * 0.30);
  if (spot.inside) {
    return light * 0.45 + ROSE * (near * 0.8 * look.heart.w);
  }
  return light;
}

// Her heart as a light.
fn heart_light(spot: Spot) -> vec3<f32> {
  let facing = clamp(dot(spot.normal, spot.view), 0.0, 1.0);
  let core = mix(ROSE, vec3<f32>(1.0, 0.62, 0.92), pow(facing, 5.0));
  return core * ((0.42 + 0.62 * facing) * (0.16 + 1.3 * look.heart.w));
}

// The walls of the hollow in which it hangs.
fn wall(spot: Spot) -> vec3<f32> {
  let facing = clamp(dot(spot.normal, spot.view), 0.0, 1.0);
  let at = vec2<f32>(spot.uv.x * 3.0 + 10.0, spot.uv.y * 2.0 + 10.0);
  let fold = noise(at, 7u);
  let flesh = spot.colour * ((0.35 + 0.65 * facing) * (0.6 + 0.8 * fold));
  let warm = (0.05 + 0.42 * look.heart.w) * (0.5 + 0.5 * fold);
  return flesh + ROSE * warm;
}

// --------------------------------------------------------------------------
// Pixels
// --------------------------------------------------------------------------

// The colour of the fog toward `rel`, as in flat.wgsl.
fn fog_toward(rel: vec3<f32>) -> vec3<f32> {
  let sun_side = frame.fog_flags.y;
  if (sun_side == 0.0) {
    return frame.fog_colour.rgb;
  }
  let dir = rel / max(length(rel), 0.001);
  let height = sqrt(max(dir.y, 0.0));
  let open = mix(frame.fog_colour.rgb, frame.sky_zenith.rgb, height);
  let band = clamp(1.0 - abs(dir.y) / frame.sky_zenith.w, 0.0, 1.0);
  let along = dir.x * sun_side / max(length(dir.xz), 0.001);
  let side = 0.3 + 0.7 * clamp(along, 0.0, 1.0);
  return mix(open, frame.sky_glow.rgb, frame.sky_glow.w * band * side);
}

// How much of the fog lies before `rel`, 0 to 1, as in flat.wgsl.
fn fog_share(rel: vec3<f32>) -> f32 {
  let cylinder = max(length(rel.xz), abs(rel.y));
  let by_distance = clamp(
    (cylinder - frame.fog_ramp.x) / (frame.fog_ramp.y - frame.fog_ramp.x),
    0.0,
    1.0
  );
  var by_env = 0.0;
  if (frame.fog_flags.x > 0.5) {
    by_env = clamp(
      (length(rel) - frame.fog_ramp.z)
        / (frame.fog_ramp.w - frame.fog_ramp.z),
      0.0,
      1.0
    );
  }
  return max(by_distance, by_env);
}

// The colour `colour` at `rel` from the eye behind the fog, as fog_mix in
// flat.wgsl has it, in an evening too (R713). In the End there is none.
fn in_fog(colour: vec3<f32>, rel: vec3<f32>) -> vec3<f32> {
  let amount = fog_share(rel);
  if (twilight.zenith.w > 0.0 && frame.fog_flags.x < 0.5) {
    let dir = rel / max(length(rel), 0.001);
    let away = max(length(rel.xz), abs(rel.y)) / frame.fog_ramp.y;
    let fog_colour = frame.fog_colour.rgb;
    let open = twilight.halo.w;
    return evening_fog(colour, fog_colour, dir, away, amount, open);
  }
  return mix(colour, fog_toward(rel), amount);
}

// How far a place of the breast lies from the edge of what stands open:
// below 0 it is open. Everywhere else it is far.
fn from_opening(spot: Spot) -> f32 {
  if (spot.kind != BODY || look.night.w <= 0.0) {
    return 9.0;
  }
  let aside = (PI - abs(spot.uv.y) / TURN) * GIRTH;
  let along = spot.uv.x - BREAST;
  return length(vec2<f32>(aside, along) / OPENS) - look.night.w;
}

// What is solid.
@fragment
fn fs_solid(in: PointOut) -> @location(0) vec4<f32> {
  // The derivatives come first, before any branch.
  let across = dpdx(in.uv);
  let down = dpdy(in.uv);
  let spot = spot_at(in, max(length(across), length(down)));
  let night = night_at(spot.far);
  let opening = from_opening(spot);
  if (opening < 0.0) {
    discard;
  }
  if (spot.kind == WEB) {
    // The skins of the wings go up in light, piece by piece.
    let piece = noise(spot.uv * vec2<f32>(1.3, 2.2), 9u);
    if (night > 0.02 + 0.96 * piece) {
      discard;
    }
  }
  var colour = vec3<f32>(0.0);
  if (spot.kind == HEART) {
    colour = shown(heart_light(spot));
  } else if (spot.kind == WALL) {
    colour = wall(spot);
  } else if (spot.kind == FLAKE) {
    colour = shown(glass(spot));
  } else {
    if (night < 1.0) {
      colour = animal(spot) * look.light.rgb;
    }
    if (night > 0.0) {
      let share = smoothstep(0.0, 1.0, night);
      colour = mix(colour, shown(glass(spot)), share);
      // Where it comes over her it is brightest.
      colour = colour + FROST * (night * (1.0 - night) * 1.6);
    }
    let rim = bell(opening, 0.07) * smoothstep(0.0, 0.4, look.night.w);
    let hot = mix(vec3<f32>(0.55, 0.06, 0.20), ROSE, night);
    colour = colour + hot * (rim * (0.35 + look.heart.w));
  }
  let bright = clamp(colour, vec3<f32>(0.0), vec3<f32>(1.0));
  let white = mix(bright, vec3<f32>(1.0), 0.9 * look.night.y);
  let fogged = in_fog(white, spot.rel);
  return vec4<f32>(fogged, 1.0);
}

// Bones and heart, which shine through the glass.
@fragment
fn fs_inner(in: PointOut) -> @location(0) vec4<f32> {
  let spot = spot_at(in, 1.0);
  let facing = clamp(dot(spot.normal, spot.view), 0.0, 1.0);
  var light = vec3<f32>(0.0);
  if (spot.kind == HEART) {
    light = heart_light(spot) * 0.9;
  } else {
    let near = bell(spot.straight, 1.5);
    let steady = (0.10 + 0.62 * pow(facing, 1.5)) * 0.72;
    let runs = 0.25 * running(spot.far) * facing;
    light = mix(FROST, ROSE, 0.75 * near) * (steady + runs);
  }
  let much = night_at(spot.far) * (1.0 - look.night.y);
  let clear = 1.0 - fog_share(spot.rel);
  return vec4<f32>(shown(light * much) * clear, 1.0);
}

// The curtains of light that hang from the bones and have no edge.
@fragment
fn fs_veil(in: PointOut) -> @location(0) vec4<f32> {
  let spot = spot_at(in, 1.0);
  let u = spot.uv.x;
  let v = spot.uv.y;
  let flow = look.time.x * FLOWS;
  let broad = noise(vec2<f32>(u * 2.2 + 90.0, v * 0.9 - flow * 0.5), 11u);
  let fine = noise(vec2<f32>(u * 6.5, v * 1.3 - flow), 12u);
  let folds = pow(broad, 1.5) + 0.6 * fine * fine;
  let hue = noise(vec2<f32>(u * 0.35 + 30.0, v * 0.6), 13u);
  let ends = v + 0.35 * noise(vec2<f32>(u * 2.4, 3.0), 14u);
  let end = 1.0 - smoothstep(0.75, 1.5, ends);
  let fibre = 1.0 - smoothstep(0.0, 0.3, abs(fract(u * 2.0) - 0.5) * 2.0);
  let thin = 1.0 - 0.5 * abs(dot(spot.normal, spot.view));
  var much = 0.10
    + 0.62 * folds
    + 0.10 * fibre
    + 0.28 * bell(v, 0.10)
    + 0.25 * running(spot.far);
  if (spot.extra > 1.5) {
    // The collar is brightest at its edge.
    much = much * (0.6 + 0.8 * smoothstep(0.3, 1.0, v));
  }
  let glow = look.night.z;
  let calm = oil(0.02 + 0.55 * v + 0.20 * hue);
  let colour = mix(calm, WOUND, 0.45 * glow)
    * (1.0 + 0.9 * glow * (1.0 - 0.6 * clamp(v, 0.0, 1.0)));
  let there = night_at(spot.far) * (1.0 - look.night.y);
  let light = colour * (much * end * thin * there);
  let clear = 1.0 - fog_share(spot.rel);
  return vec4<f32>(shown(light) * clear, 1.0);
}
