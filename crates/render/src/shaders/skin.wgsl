// Skin: the faces of the entity and player models that show a picture.
// Each face is two triangles. A fragment reads the one texel under it
// from the skin sheet, so the picture shows texel by texel as the CPU
// path draws it (skin_face.rs). Draws that take the fog say so in their
// draw slot, as in flat.wgsl.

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
@group(2) @binding(0) var sheet: texture_2d<f32>;

struct VertexIn {
  @location(0) position: vec3<f32>,
  @location(1) uv: vec2<f32>,
  @location(2) rect: vec4<u32>,
  @location(3) light: f32,
  @location(4) overlay: vec4<f32>,
  @location(5) tint: vec3<f32>,
};

struct VertexOut {
  @builtin(position) clip: vec4<f32>,
  @location(0) rel: vec3<f32>,
  @location(1) uv: vec2<f32>,
  @location(2) @interpolate(flat) rect: vec4<u32>,
  @location(3) @interpolate(flat) light: f32,
  @location(4) @interpolate(flat) overlay: vec4<f32>,
  @location(5) @interpolate(flat) tint: vec3<f32>,
};

// The lowest alpha byte of a texel that is drawn (skin.rs SOLID_ALPHA).
const SOLID_ALPHA: f32 = 128.0;

@vertex
fn vs_main(v: VertexIn) -> VertexOut {
  var out: VertexOut;
  let rel = v.position + draw.origin.xyz;
  out.clip = frame.proj * (frame.view * vec4<f32>(rel, 1.0));
  out.rel = rel;
  out.uv = v.uv;
  out.rect = v.rect;
  out.light = v.light;
  out.overlay = v.overlay;
  out.tint = v.tint;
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
  // The texel under the fragment, kept inside the face's rectangle so
  // that an edge never reads the neighbouring picture.
  let at = vec2<i32>(floor(in.uv));
  let low = vec2<i32>(in.rect.xy);
  let high = vec2<i32>(in.rect.zw);
  let texel = textureLoad(sheet, clamp(at, low, high), 0);
  if (texel.a * 255.0 + 0.5 < SOLID_ALPHA) {
    discard;
  }
  // The CPU path rounds each channel to a byte after the overlay and
  // again after the light (skin_face.rs), so the same is done here. The
  // colour that goes into the fog is then the CPU's, byte for byte.
  // The tint multiplies the texel before that and is rounded too, as
  // tint_texel does (potion_look.rs). A white tint changes nothing.
  let shown = floor(texel.rgb * in.tint * 255.0 + 0.5) / 255.0;
  let blended = mix(shown, in.overlay.rgb, in.overlay.a);
  let tinted = floor(blended * 255.0 + 0.5);
  let lit = min(floor(tinted * in.light + 0.5), vec3<f32>(255.0)) / 255.0;
  return vec4<f32>(fog_mix(lit, in.rel), 1.0);
}
