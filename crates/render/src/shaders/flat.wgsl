// Flat: entity boxes, the hand, and the overlay lines. Each vertex has a
// position relative to the eye and a final colour, as the CPU entity
// model records them (flat_batch.rs). Draws that take the fog say so in
// their draw slot, so the hand skips it as the CPU hand does.

struct Frame {
  view: mat4x4<f32>,
  proj: mat4x4<f32>,
  fog_colour: vec4<f32>,
  fog_ramp: vec4<f32>,
  fog_flags: vec4<f32>,
  fade_colour: vec4<f32>,
};

struct Draw {
  origin: vec4<f32>,
  flags: vec4<f32>,
};

@group(0) @binding(0) var<uniform> frame: Frame;
@group(1) @binding(0) var<uniform> draw: Draw;

struct VertexIn {
  @location(0) position: vec3<f32>,
  @location(1) colour: vec3<f32>,
};

struct VertexOut {
  @builtin(position) clip: vec4<f32>,
  @location(0) rel: vec3<f32>,
  @location(1) colour: vec3<f32>,
};

// How far a line vertex moves toward the eye along its view ray, in
// blocks, so an outline on a block face wins the depth test (R136).
const LINE_NUDGE: f32 = 0.003;

@vertex
fn vs_main(v: VertexIn) -> VertexOut {
  var out: VertexOut;
  let rel = v.position + draw.origin.xyz;
  out.clip = frame.proj * (frame.view * vec4<f32>(rel, 1.0));
  out.rel = rel;
  out.colour = v.colour;
  return out;
}

// The same as vs_main, with the vertex nudged along its ray toward the
// eye. The screen position does not change; the depth does.
@vertex
fn vs_line(v: VertexIn) -> VertexOut {
  let rel = v.position + draw.origin.xyz;
  let length_rel = max(length(rel), 0.001);
  let nudged = rel * (1.0 - LINE_NUDGE / length_rel);
  var out: VertexOut;
  out.clip = frame.proj * (frame.view * vec4<f32>(nudged, 1.0));
  out.rel = nudged;
  out.colour = v.colour;
  return out;
}

// The colour after the distance fog, when this draw takes the fog.
fn fog_mix(colour: vec3<f32>, rel: vec3<f32>) -> vec3<f32> {
  if (draw.flags.x < 0.5) {
    return colour;
  }
  let horizontal = length(rel.xz);
  let vertical = abs(rel.y);
  let cylinder = max(horizontal, vertical);
  let by_distance = clamp(
    (cylinder - frame.fog_ramp.x) / (frame.fog_ramp.y - frame.fog_ramp.x),
    0.0,
    1.0
  );
  var by_env = 0.0;
  if (frame.fog_flags.x > 0.5) {
    let dist = length(rel);
    by_env = clamp(
      (dist - frame.fog_ramp.z) / (frame.fog_ramp.w - frame.fog_ramp.z),
      0.0,
      1.0
    );
  }
  let amount = max(by_distance, by_env);
  return mix(colour, frame.fog_colour.rgb, amount);
}

@fragment
fn fs_main(in: VertexOut) -> @location(0) vec4<f32> {
  return vec4<f32>(fog_mix(in.colour, in.rel), 1.0);
}
