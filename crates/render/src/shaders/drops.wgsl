// Drops: the drops, the flakes and the splashes about the eye (R710;
// docs/sky_design.md, 3.5). There is no vertex buffer: the place of drop i
// is a formula of i, of the time and of the eye.
//
// Nothing falls yet. The figures of sky_constants.rs, twilight.wgsl,
// shower.wgsl and overhead.wgsl stand before this text.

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

struct Drops {
  // The eye wrapped to the box of the drops, and the seconds.
  eye: vec4<f32>,
  // The speed of the eye in blocks a second, and how many drops there are.
  speed: vec4<f32>,
  // The colour of a drop, and the width of a pixel a block away.
  wet: vec4<f32>,
  // The colour of a flake, and 1 in the draw of the flakes.
  white: vec4<f32>,
}

@group(0) @binding(0) var<uniform> frame: Frame;
@group(0) @binding(1) var<uniform> twilight: Twilight;
@group(0) @binding(2) var<uniform> shower: Shower;
@group(0) @binding(3) var strengths: texture_2d<u32>;
@group(1) @binding(0) var<uniform> drops: Drops;
// How high each column about the eye reaches, and what falls there
// (RainColumns).
@group(1) @binding(1) var columns: texture_2d<i32>;

// A corner of a quad, which lies out of the view: nothing is drawn.
@vertex
fn vs_drops(
  @builtin(vertex_index) corner: u32,
  @builtin(instance_index) number: u32,
) -> @builtin(position) vec4<f32> {
  return vec4<f32>(2.0, 2.0, 0.0, 1.0);
}

@fragment
fn fs_drops() -> @location(0) vec4<f32> {
  return vec4<f32>(drops.wet.rgb, 0.0);
}
