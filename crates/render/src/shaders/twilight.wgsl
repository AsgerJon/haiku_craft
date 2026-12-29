// The twilight, shared by every shader that shows the sky, the clouds, the
// fog or the water. Rust puts the constants in front of this text, from the
// ones the processor draws with. Each shader declares
//   @group(g) @binding(b) var<uniform> twilight: Twilight;
// at a place of its own. While twilight.zenith.w, the level, is 0 and
// twilight.sun.w, how far the sky is shut, is 0, none of this is called.
//
// Nothing here may name what only clouds.wgsl has. WGSL looks up every
// name, also in functions that nobody calls.

struct Twilight {
  // The sky, each colour multiplied by itself, 0 to 1. The last lanes: the
  // level, the side of the sun (1 east, -1 west), the light on an underside
  // and on a top, what cloud takes of it, the place of the edge of the
  // night, the glow about the sun, the shafts, how open the sky is over the
  // eye.
  zenith: vec4<f32>,
  deep: vec4<f32>,
  sun_high: vec4<f32>,
  sun_mid: vec4<f32>,
  sun_low: vec4<f32>,
  far_high: vec4<f32>,
  far_mid: vec4<f32>,
  far_low: vec4<f32>,
  halo: vec4<f32>,
  // Colours as they are, 0 to 1.
  glow: vec4<f32>,
  mist_near: vec4<f32>,
  mist_far: vec4<f32>,
  lit_near: vec4<f32>,
  lit_far: vec4<f32>,
  ember_near: vec4<f32>,
  ember_far: vec4<f32>,
  shade_near: vec4<f32>,
  shade_far: vec4<f32>,
  shaft_dark: vec4<f32>,
  // The direction of the sun, and how far the sky is shut.
  sun: vec4<f32>,
  // What the rim of its picture is multiplied by, and the rain level.
  sun_tint: vec4<f32>,
}

// Two colours mixed as light, `t` of the way from a to b. So orange and blue
// meet in rose and not in grey.
fn light_mix(a: vec3<f32>, b: vec3<f32>, t: f32) -> vec3<f32> {
  return sqrt(max(a * a + (b * b - a * a) * t, vec3<f32>(0.0)));
}

// How far a direction looks to the side of the sun, 0 to 1.
fn sunward(dir: vec3<f32>) -> f32 {
  let s = 0.5 + 0.5 * dir.x * twilight.deep.w;
  return s * s * (3.0 - 2.0 * s);
}

// How much of the sun the clouds in a direction still have, 0 to 1.
fn still_lit(dir: vec3<f32>) -> f32 {
  let front = twilight.far_high.w;
  let place = dir.x * twilight.deep.w;
  return smoothstep(front - FRONT_HALF, front + FRONT_HALF, place);
}

// The empty sky of the twilight along a unit direction, 0 to 1.
fn twilight_sky(dir: vec3<f32>) -> vec3<f32> {
  let w = sunward(dir);
  let e = exp2(-abs(dir.y) * mix(FAR_LAYERS, SUN_LAYERS, w));
  var top = twilight.zenith.rgb;
  var high = mix(twilight.far_high.rgb, twilight.sun_high.rgb, w);
  var far_mid = twilight.far_mid.rgb;
  if (dir.y < 0.0) {
    top = twilight.deep.rgb;
    high = twilight.deep.rgb;
    far_mid = twilight.far_low.rgb;
  }
  let mid = mix(far_mid, twilight.sun_mid.rgb, w);
  let low = mix(twilight.far_low.rgb, twilight.sun_low.rgb, w * w);
  var c = top + (high - top) * e.x + (mid - high) * e.y + (low - mid) * e.z;
  let near = max(dot(dir, twilight.sun.xyz), 0.0);
  let strong = twilight.far_mid.w;
  c = mix(c, twilight.halo.rgb, HALO_SHARE * strong * pow(near, HALO_POWER));
  let glare = GLARE_SHARE * strong * pow(near, GLARE_POWER);
  c = mix(c, twilight.halo.rgb, glare);
  return sqrt(max(c, vec3<f32>(0.0)));
}

// The colour of the fog in a direction: `fog` is that of the frame, already
// grey as far as the sky is shut.
fn fog_behind(fog: vec3<f32>, dir: vec3<f32>) -> vec3<f32> {
  return mix(fog, twilight_sky(dir), twilight.zenith.w);
}

// The land in the thin violet air of the evening and in the fog. `away` is
// how far it is as a share of the render distance, `amount` that of the fog,
// and `open` the level of the light of the sky there over 15.
fn evening_fog(
  colour: vec3<f32>,
  fog: vec3<f32>,
  dir: vec3<f32>,
  away: f32,
  amount: f32,
  open: f32,
) -> vec3<f32> {
  let level = twilight.zenith.w;
  let behind = fog_behind(fog, dir);
  let part = smoothstep(AIR_START, 1.0, away);
  let w = sunward(dir);
  let shade = mix(twilight.shade_far.rgb, twilight.shade_near.rgb, w);
  let air = mix(shade, behind, part);
  let seen = mix(colour, air, AIR_SHARE * level * part * open);
  return mix(seen, behind, amount);
}

// The upper face of water with the sky in it: that of the evening, or the
// grey one of a shut sky. The last lane is the share, by which the alpha of
// the water goes toward 1.
fn water_face(
  colour: vec3<f32>,
  fog: vec3<f32>,
  dir: vec3<f32>,
  open: f32,
) -> vec4<f32> {
  let level = twilight.zenith.w;
  let closed = twilight.sun.w;
  let full = max(level, closed);
  if (full <= 0.0) {
    return vec4<f32>(colour, 0.0);
  }
  let up = abs(dir.y);
  // A look straight down may come out a hair longer than 1.
  let slant = max(1.0 - up, 0.0);
  var share = WATER_LEAST + WATER_MORE * pow(slant, WATER_POWER);
  share = (share + (1.0 - share) * WATER_RAIN * closed) * full * open;
  let back = normalize(vec3<f32>(dir.x, up * WATER_DRAW, dir.z));
  let grey = fog * mix(1.0, WATER_GREY, closed);
  let sky = mix(grey, twilight_sky(back), level / full);
  return vec4<f32>(light_mix(colour, sky, share), share);
}

// The light of a texel of the picture of the sun, 0 to 1: a hot body and a
// rim in the glow. It sinks behind the land and is not cut by the horizon,
// which is the matter of sky.wgsl (R707, R712).
fn low_sun(texel: vec3<f32>) -> vec3<f32> {
  let level = twilight.zenith.w;
  let body = smoothstep(SUN_CORE_START, SUN_CORE_END, texel.b) * level;
  let bright = max(texel.r, max(texel.g, texel.b));
  let tinted = texel * twilight.sun_tint.rgb;
  let rim = mix(tinted, twilight.glow.rgb * bright, SUN_RIM * level);
  return mix(rim, SUN_HOT * bright, body);
}

// The share that a star keeps: little beside the sunset, and none low over
// the horizon while it rains.
fn star_left(dir: vec3<f32>) -> f32 {
  let bright = sunward(dir) * exp2(-max(dir.y, 0.0) * STAR_SLOPE);
  let low = 1.0 - smoothstep(RAIN_STARS_START, RAIN_STARS_END, dir.y);
  return (1.0 - STAR_GLOW * twilight.zenith.w * bright)
    * (1.0 - twilight.sun_tint.w * low);
}
