// The light on the clouds, for clouds.wgsl alone: at dusk and under rain.
// It stands behind twilight.wgsl and shower.wgsl and uses `cloud`,
// `rise_at` and `cloud_bytes` of clouds.wgsl.

// The faces, as `face_code` gives them.
const FACE_TOP: u32 = 0u;
const FACE_UNDER: u32 = 1u;
const FACE_ACROSS: u32 = 2u;
const FACE_WEST: u32 = 3u;
const FACE_EAST: u32 = 4u;

// How much of the low sun a face gets by the way it looks, before a slope.
fn face_reach(face: u32) -> f32 {
  if (face == FACE_TOP) {
    return twilight.sun_mid.w;
  }
  if (face == FACE_UNDER) {
    return twilight.sun_high.w;
  }
  if (face == FACE_ACROSS) {
    return ACROSS_SIDE;
  }
  if ((face == FACE_EAST) == (twilight.deep.w > 0.0)) {
    return SUNWARD_SIDE;
  }
  return LEE_SIDE;
}

// The shade of a cloud `rise` blocks high in a direction, at dusk.
fn dusk_shade(dir: vec3<f32>, rise: f32) -> vec3<f32> {
  let shade =
    mix(twilight.shade_far.rgb, twilight.shade_near.rgb, sunward(dir));
  return shade * (THIN_SHADE - THICK_SHADE * min(rise / MOST_RISE, 1.0));
}

// The face of a cloud in the light of the low sun. `rise` is its true
// height, `y` the height over 192 where the ray came in, and `entry` how far
// away that is. Three reads of the map.
fn dusk_face(
  face: u32,
  cell: vec2<i32>,
  dir: vec3<f32>,
  rise: f32,
  y: f32,
  entry: f32,
) -> vec3<f32> {
  let side = i32(twilight.deep.w);
  let first = rise_at(cell + vec2<i32>(AHEAD_1 * side, 0), 1);
  let second = rise_at(cell + vec2<i32>(AHEAD_2 * side, 0), 1);
  let third = rise_at(cell + vec2<i32>(AHEAD_3 * side, 0), 1);
  let ahead = vec3<f32>(first, second, third);
  let cover = max(ahead - vec3<f32>(y), vec3<f32>(0.0));
  let through = exp2(-dot(cover, TAKES) * twilight.sun_low.w);
  // Steps far away are not told apart: each has the light of its slope.
  var reach = face_reach(face);
  if (face != FACE_UNDER) {
    let lean = twilight.sun_mid.w + SLOPE_GAIN * (rise - first);
    let soft = clamp(lean, SLOPE_LEAST, 1.0);
    var own = SLOPE_SIDE;
    if (face == FACE_TOP) {
      own = SLOPE_TOP;
    }
    let far = smoothstep(SLOPE_START, SLOPE_END, entry);
    reach = mix(reach, soft, own + (1.0 - own) * far);
  }
  let still = still_lit(dir);
  let lit = through * reach * still;
  let w = sunward(dir);
  let shade = dusk_shade(dir, rise);
  let ember = mix(twilight.ember_far.rgb, twilight.ember_near.rgb, w);
  let full = mix(twilight.lit_far.rgb, twilight.lit_near.rgb, w);
  let c = mix(mix(shade, ember, lit), mix(ember, full, lit), lit);
  let near = max(dot(dir, twilight.sun.xyz), 0.0);
  let rim = pow(near, RIM_POWER) * exp2(-rise / TWILIGHT_RIM);
  return mix(c, twilight.glow.rgb, RIM_SHARE * rim * still);
}

// What a rain cloud leaves a face of the light, in x, and how much of a
// rain cloud it is, in y. `bytes` are those of the cell, 0 to 1.
fn under_rain(face: u32, bytes: vec2<f32>, y: f32) -> vec2<f32> {
  let swell = swell_of(depth_of(bytes.y));
  let strength = STRENGTH_FLOOR + (1.0 - STRENGTH_FLOOR) * bytes.x;
  let thick = smoothstep(UNDER_START, UNDER_END, strength);
  let under = mix(UNDER_THIN, UNDER_THICK, thick)
    * mix(1.0, UNDER_STORM, shower.state.z * swell);
  let way = smoothstep(-4.0, SIDE_BLOCKS, y);
  var left = mix(under * 1.15, 1.0, way);
  if (face == FACE_UNDER) {
    left = under;
  }
  if (face == FACE_TOP) {
    left = mix(0.93, 1.0, way);
  }
  return vec2<f32>(left, swell * shower.view.x);
}

// The colour of a face. `own` is that of today, for a cloud of no more than
// MOST_RISE blocks, and `place` where the ray came in, from the eye.
fn cloud_tone(
  own: vec3<f32>,
  face: u32,
  cell: vec2<i32>,
  dir: vec3<f32>,
  rise: f32,
  entry: f32,
) -> vec3<f32> {
  let level = twilight.zenith.w;
  let at = clamp(cloud.eye.z + dir.y * entry, 0.0, rise);
  var c = own;
  var k = 1.0;
  if (shower.state.y > 0.0) {
    let rain = under_rain(face, cloud_bytes(cell, 1), at);
    k = mix(1.0, rain.x, rain.y);
    c = c * k * mix(vec3<f32>(1.0), COOL, rain.y * (1.0 - rain.x));
  }
  if (level > 0.0) {
    var y = at;
    if (face == FACE_TOP) {
      y = rise;
    }
    if (face == FACE_UNDER) {
      y = 0.0;
    }
    var dusk = dusk_face(face, cell, dir, rise, y, entry);
    if (k < 1.0) {
      let deep = dusk_shade(dir, rise) * mix(SHADE_LEAST, 1.0, k);
      dusk = light_mix(deep, dusk, k * k);
    }
    c = mix(c, dusk, level);
  }
  if (shower.flash_a.w > 0.0) {
    let place = vec3<f32>(0.0, cloud.eye.z, 0.0) + dir * entry;
    c = mix(c, FLASH_TONE, flash_at(place, FLASH_BLOCKS, 0.4));
  }
  return c;
}

// The haze and the inside of a cloud. `own` is the colour of today and
// `ready` the readiness of the cell where the ray meets y 192.
fn cloud_mist(own: vec3<f32>, dir: vec3<f32>, ready: f32) -> vec3<f32> {
  var k = 1.0;
  if (shower.state.y > 0.0) {
    let swell = smoothstep(0.3, 1.0, swell_of(depth_of(ready)));
    let left = mix(MIST_RAIN, MIST_STORM, shower.state.z);
    k = mix(1.0, mix(left, 0.9, shower.view.z), swell);
  }
  let level = twilight.zenith.w;
  if (level <= 0.0) {
    return own * k;
  }
  let w = sunward(dir);
  let still = still_lit(dir);
  let shine = mix(twilight.mist_far.rgb, twilight.mist_near.rgb, w);
  let shade = mix(twilight.shade_far.rgb, twilight.shade_near.rgb, w);
  let near = max(dot(dir, twilight.sun.xyz), 0.0);
  var c = mix(shade, shine, MIST_LIGHT * still);
  c = mix(c, twilight.glow.rgb, MIST_GLOW * pow(near, RIM_POWER) * still);
  if (k < 1.0) {
    c = light_mix(shade * mix(SHADE_LEAST, 1.0, k), c, k * k);
  }
  return mix(own * k, c, level);
}

// The shafts of light over the open sky: their colour, and their share in
// the last lane. Nothing is read where the share is 0.
fn shafts(dir: vec3<f32>) -> vec4<f32> {
  let none = vec4<f32>(0.0, 0.0, 0.0, 0.0);
  let under = smoothstep(0.0, SHAFT_UNDER, -cloud.eye.z);
  let sun = vec3<f32>(twilight.sun.x, max(twilight.sun.y, SHAFT_SUN), 0.0);
  let near = max(dot(dir, sun), 0.0);
  let disc = smoothstep(DISC_START, DISC_END, dot(dir, twilight.sun.xyz));
  let share = SHAFT_SHARE * twilight.far_low.w * twilight.zenith.w
    * pow(near, SHAFT_POWER) * smoothstep(0.0, SHAFT_FOOT, dir.y)
    * under * (1.0 - disc) - SHAFT_LEAST;
  if (share <= 0.0) {
    return none;
  }
  var shut = 0.0;
  for (var i = 0u; i < SHAFT_STEPS; i = i + 1u) {
    let part = (f32(i) + 0.5) / f32(SHAFT_STEPS);
    let to = mix(dir, sun, part * SHAFT_REACH);
    let place = cloud.eye.xy + to.xz * (-cloud.eye.z / to.y / CELL_BLOCKS);
    let rise = rise_at(vec2<i32>(floor(place)), 1);
    shut = shut + (1.0 - 0.5 * part) * min(rise / SHAFT_FULL, 1.0);
  }
  // The weights 1 - part / 2 have the mean 3 / 4.
  let open = exp2(-SHAFT_DENSE * shut / (0.75 * f32(SHAFT_STEPS)));
  let c = mix(twilight.shaft_dark.rgb, twilight.glow.rgb, open);
  return vec4<f32>(c, share);
}
