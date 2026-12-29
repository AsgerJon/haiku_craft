// The showers: how deep in one a cell of the cloud map lies, and what that
// makes of its cloud. For clouds.wgsl, rain.wgsl, drops.wgsl and the
// vertices of the land. Each declares
//   @group(g) @binding(b) var<uniform> shower: Shower;
// While shower.state.y is 0 nothing has gathered and none of it is called.

struct Shower {
  // The share of the land under rain clouds, how far young clouds have
  // swollen, the storm, and the depth at which rain is full.
  state: vec4<f32>,
  // How far the sky is shut, the rain, the last thin rain, and the height
  // of the highest cloud there may be.
  levels: vec4<f32>,
  // How dark the clouds are by their age, how far one sees inside of one,
  // how far the eye is over the layer, and the seconds.
  view: vec4<f32>,
  // The way of the wind, east and south, the render distance in blocks,
  // and one over the blocks of rain that hide what is behind them.
  wind: vec4<f32>,
  // The horizon of the day, already grey as far as the sky is shut, and how
  // much of a day it is, 0 at night.
  horizon: vec4<f32>,
  // Today's glow over the horizon, and its strength.
  dusk: vec4<f32>,
  // The colour of a cloud's side that looks at the sun, by day, and how low
  // the sun is.
  side: vec4<f32>,
  // The direction of the sun, and how much of it comes over the horizon.
  sun: vec4<f32>,
  // The sunlight on the rain, and how much of a bow its height allows.
  shine: vec4<f32>,
  // The two strongest lightnings: from the eye east and south, the height
  // over 192, and the strength.
  flash_a: vec4<f32>,
  flash_b: vec4<f32>,
}

// How deep in a shower a cell of the readiness `ready`, 0 to 1, lies.
fn depth_of(ready: f32) -> f32 {
  return ready - (1.0 - shower.state.x);
}

// How far the clouds have swollen at a depth, 0 to 1.
fn swell_of(depth: f32) -> f32 {
  return shower.state.y * smoothstep(SWELL_START, SWELL_END, depth);
}

// How near to the middle of its shower a depth is, 0 to 1.
fn core_of(depth: f32) -> f32 {
  return smoothstep(FALL_FROM, shower.state.w, depth);
}

// The height of a cloud whose cell has the byte `value` and the readiness
// `ready`, both 0 to 1. `own` is its height in clear weather.
fn gathered_rise(own: f32, value: f32, ready: f32) -> f32 {
  let depth = depth_of(ready);
  let swell = swell_of(depth);
  if (swell <= 0.0) {
    return own;
  }
  let strength = STRENGTH_FLOOR + (1.0 - STRENGTH_FLOOR) * value;
  let lifted = strength + SWELL * swell;
  if (lifted <= 0.0) {
    return own;
  }
  let high = max(floor(sqrt(lifted) * MOST_RISE + 0.5), LEAST_RISE);
  let more = mix(TALL_RAIN, TALL_STORM, shower.state.z)
    * smoothstep(0.0, 1.0, swell)
    * smoothstep(TALL_START, TALL_END, strength) * core_of(depth);
  let tall = min(floor(high * (1.0 + more) + 0.5), MOST_TALL);
  return max(tall, own);
}

// What the lightnings of the frame add at a place from the eye: `reach` is
// how far their light goes, in blocks, `tail` how much of it goes on.
fn flash_at(place: vec3<f32>, reach: f32, tail: f32) -> f32 {
  let a = (place - shower.flash_a.xzy) / reach;
  let b = (place - shower.flash_b.xzy) / reach;
  let near_a = dot(a, a);
  let near_b = dot(b, b);
  let one = exp(-near_a) + tail * exp(-near_a / 7.0);
  let two = exp(-near_b) + tail * exp(-near_b / 7.0);
  return min(one * shower.flash_a.w + two * shower.flash_b.w, 1.0);
}
