// Skin: the faces of the entity and player models that show a picture.
// Each face is two triangles, drawn from one instance. A fragment reads
// the one texel under it from the skin sheet, so the picture shows texel by
// texel as the CPU path draws it (skin_face.rs). Draws that take the fog say
// so in their draw slot, as in flat.wgsl.

struct Frame {
  view: mat4x4<f32>,
  proj: mat4x4<f32>,
  fog_colour: vec4<f32>,
  fog_ramp: vec4<f32>,
  // z and w: how far the picture of the shimmer has moved (R590).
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
@group(2) @binding(0) var sheet: texture_2d<f32>;
// The light of the shimmer over worn armour and wings (GlintArt, R590).
@group(3) @binding(0) var glint: texture_2d<f32>;

// A face: one instance for its six vertices (gpu_skins.rs, R648).
struct FaceIn {
  // The corners from the eye, as seen from outside the box.
  @location(0) top_left: vec3<f32>,
  @location(1) top_right: vec3<f32>,
  @location(2) bottom_right: vec3<f32>,
  @location(3) bottom_left: vec3<f32>,
  // The first and the last texel. The upper half of the third word is the
  // number of texels to a 16th of a block on a face that shimmers, else 0.
  @location(4) rect: vec4<u32>,
  @location(5) light: f32,
  @location(6) overlay: vec4<f32>,
  // The colour in bytes; the last one is not read.
  @location(7) tint: vec4<f32>,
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

// The texels on each side of the shimmer (GLINT_SIDE in glint_art.rs).
const GLINT_SIDE: u32 = 256u;

// Its texels over a 16th of a block (UNIT_GLINT in world_glint.rs).
const UNIT_GLINT: f32 = 4.0;

@vertex
fn vs_main(@builtin(vertex_index) index: u32, f: FaceIn) -> VertexOut {
  var out: VertexOut;
  // The corner of each vertex: the two triangles of the face (CORNER_ORDER
  // in gpu_pipeline.rs, R648).
  var order = array<u32, 6>(0u, 1u, 2u, 0u, 2u, 3u);
  var places = array<vec3<f32>, 4>(
    f.top_left, f.top_right, f.bottom_right, f.bottom_left
  );
  // The face goes from the start of its first texel to the end of its last
  // one. The numbers are whole and small, so a float holds each of them.
  let start = vec2<f32>(f.rect.xy);
  let end = vec2<f32>((f.rect.zw & vec2<u32>(0xffffu)) + vec2<u32>(1u));
  var uvs = array<vec2<f32>, 4>(
    start, vec2<f32>(end.x, start.y), end, vec2<f32>(start.x, end.y)
  );
  let corner = order[index];
  let rel = places[corner] + draw.origin.xyz;
  out.clip = frame.proj * (frame.view * vec4<f32>(rel, 1.0));
  out.rel = rel;
  out.uv = uvs[corner];
  out.rect = f.rect;
  out.light = f.light;
  out.overlay = f.overlay;
  out.tint = f.tint.rgb;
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
  // The texel under the fragment, kept inside the face's rectangle so
  // that an edge never reads the neighbouring picture.
  let at = vec2<i32>(floor(in.uv));
  let low = vec2<i32>(in.rect.xy);
  let high = vec2<i32>(in.rect.zw & vec2<u32>(0xffffu));
  let spot = clamp(at, low, high);
  let texel = textureLoad(sheet, spot, 0);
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
  var lit = min(floor(tinted * in.light + 0.5), vec3<f32>(255.0)) / 255.0;
  // The shimmer over the whole texel, by its place on the face, before the
  // fog (WorldGlint::over_texel, R590).
  let fine = in.rect.z >> 16u;
  if (fine != 0u) {
    let middle =
      (vec2<f32>(spot - low) + 0.5) / f32(fine) * UNIT_GLINT;
    let place = vec2<u32>(floor(middle + frame.fog_flags.zw));
    let within = vec2<i32>(place % vec2<u32>(GLINT_SIDE));
    let light = textureLoad(glint, within, 0);
    lit = min(lit + light.rgb, vec3<f32>(1.0));
  }
  return vec4<f32>(fog_mix(lit, in.rel), 1.0);
}
