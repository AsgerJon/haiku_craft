// What reads the map of the clouds, for the shader of the clouds and that of
// the rain (R587, R710). sky_constants.rs writes the figures before this
// text, and shower.wgsl stands before it too. Each shader declares, at
// places of its own:
//   var<uniform> cloud: CloudFrame;
//   var strengths: texture_2d<u32>;
//   var lumps: texture_2d<u32>;
//
// The tables have two bytes a cell: the strength of its cloud, and how ready
// it is to rain. Nothing here may name what only one of the two shaders has,
// since WGSL looks up every name, also in functions that nobody calls.

struct CloudFrame {
  // The axes of the view. The last lanes hold the near plane, and the
  // tangents of half the field of view, across and up.
  forward: vec4<f32>,
  right: vec4<f32>,
  up: vec4<f32>,
  // The width and the height of the frame in pixels, and 1 when a cumulus
  // has a body (Fancy) or 0 when it is flat (Fast). Then how much of the sky
  // is seen through land that the fog has taken: all of it in the dream, and
  // in an evening as much as there is of it (R718).
  view: vec4<f32>,
  // The eye on the map, east and south in cells, its height over the
  // underside of the clouds in blocks, and how open the sky is over it,
  // from 0 in a cave to 1.
  eye: vec4<f32>,
  // The share of the sky the haze hides where the map has none, and where
  // it is thickest there. Then the distances between which the land melts
  // into the sky behind it, both 0 where it does not (R617).
  haze: vec4<f32>,
  // The colour of a top, on the lowest cloud and on the highest.
  top_low: vec4<f32>,
  top_high: vec4<f32>,
  // The colour of the underside, of the thinnest cloud and the thickest.
  under_thin: vec4<f32>,
  under_thick: vec4<f32>,
  // The colour of a side that looks north or south, west, and east.
  across: vec4<f32>,
  west: vec4<f32>,
  east: vec4<f32>,
  // The colour of the haze and of the inside of a cloud.
  mist: vec4<f32>,
  // The height of the cloud in blocks for each value of the map.
  rises: array<vec4<f32>, 64>,
}

// The distance of the open sky, and of what a ray never reaches.
const OPEN_SKY: f32 = 1e9;

// The slope under which a ray does not move along an axis at all.
const STILL: f32 = 1e-7;

// The strength and the readiness of a cell, or the most of each of its
// lump, 0 to 1. The map repeats.
fn cloud_bytes(cell: vec2<i32>, side: i32) -> vec2<f32> {
  let at = cell & vec2<i32>(MAP_CELLS - 1);
  if (side > 1) {
    let lump = textureLoad(lumps, at / vec2<i32>(LUMP_CELLS), 0).xy;
    return vec2<f32>(lump) / 255.0;
  }
  return vec2<f32>(textureLoad(strengths, at, 0).xy) / 255.0;
}

// The height of the cloud in blocks on a cell, or the largest of its lump
// when the walk stands on a whole one: that of clear weather while nothing
// has gathered.
fn rise_at(cell: vec2<i32>, side: i32) -> f32 {
  let bytes = cloud_bytes(cell, side);
  let value = u32(bytes.x * 255.0 + 0.5);
  let own = cloud.rises[value >> 2u][value & 3u];
  if (shower.state.y <= 0.0) {
    return own;
  }
  return gathered_rise(own, bytes.x, bytes.y);
}

// The share of a cloud that is seen so far away over the ground.
fn far_share(ground: f32) -> f32 {
  return 1.0 - smoothstep(FAR_START, FAR_END, ground);
}

// The distances at which a ray goes into and out of the layer between two
// heights over the underside of the clouds, cut off at the end of the ray.
// The first is not under the second when the ray does not meet it.
fn layer_span(slope: f32, low: f32, high: f32, end: f32) -> vec2<f32> {
  let height = cloud.eye.z;
  if (abs(slope) < STILL) {
    if (low <= height && height < high) {
      return vec2<f32>(0.0, end);
    }
    return vec2<f32>(0.0, 0.0);
  }
  let a = (low - height) / slope;
  let b = (high - height) / slope;
  return vec2<f32>(max(min(a, b), 0.0), min(max(a, b), end));
}

// How far the land at a distance has melted into the sky behind it, from 0
// to 1: not at all by day and at night (CloudRays::melted, R617, R718).
fn melted(dir: vec3<f32>, ground: f32, land: f32) -> f32 {
  if (cloud.haze.w <= 0.0 || land >= OPEN_SKY) {
    return 0.0;
  }
  let away = land * max(ground, abs(dir.y));
  let way = cloud.haze.w - cloud.haze.z;
  return clamp((away - cloud.haze.z) / way, 0.0, 1.0) * cloud.view.w;
}

// An even number from 0 to 1 for each cell.
fn dice(cell: i32, salt: i32) -> f32 {
  let s = u32(cell) * 747796405u + u32(salt) * 2891336453u + 1u;
  let w = ((s >> ((s >> 28u) + 4u)) ^ s) * 277803737u;
  return f32(((w >> 22u) ^ w) % 65536u) / 65535.0;
}
