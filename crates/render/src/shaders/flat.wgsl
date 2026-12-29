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
  // What the fog of the dream takes the colour of the sky from (R617).
  sky_zenith: vec4<f32>,
  sky_glow: vec4<f32>,
  // The eye on the map of the clouds, east and south in cells, its height
  // over their underside in blocks, and how open the sky is over it (R710).
  map_eye: vec4<f32>,
};

struct Draw {
  origin: vec4<f32>,
  flags: vec4<f32>,
};

@group(0) @binding(0) var<uniform> frame: Frame;
// The evening. sky_constants.rs writes the figures of the look before this
// text, and twilight.wgsl stands before it too. While the sky is plain
// nothing asks for them (R710, R713).
@group(0) @binding(1) var<uniform> twilight: Twilight;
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

// The colour of the fog toward `rel`: one for all, or in the dream that of
// the sky behind the place (SkyTones::along, R617).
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
  // In an evening, unless the fog has a ramp of its own, it goes behind a
  // thin violet air into the sky behind it. It has no light of the sky, so
  // the air goes by how open the sky is over the eye (Fog::over, R713).
  if (twilight.zenith.w > 0.0 && frame.fog_flags.x < 0.5) {
    let dir = rel / max(length(rel), 0.001);
    let away = cylinder / frame.fog_ramp.y;
    let fog_colour = frame.fog_colour.rgb;
    let open = twilight.halo.w;
    return evening_fog(colour, fog_colour, dir, away, amount, open);
  }
  return mix(colour, fog_toward(rel), amount);
}

@fragment
fn fs_main(in: VertexOut) -> @location(0) vec4<f32> {
  return vec4<f32>(fog_mix(in.colour, in.rel), 1.0);
}
