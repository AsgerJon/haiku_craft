// Terrain: the section meshes of the world, lit, faded, and fogged.
//
// This follows the CPU path (renderer.rs texel_colour and fog.rs) step
// for step: texel from the sheet by nearest sampling, tint when the tile
// is tinted, the light map at the vertex light levels, the face shade,
// the chunk fade toward the sky colour, and the distance fog last.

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
@group(2) @binding(0) var atlas: texture_2d<f32>;
@group(2) @binding(1) var light_map: texture_2d<f32>;
@group(2) @binding(2) var light_sampler: sampler;
@group(2) @binding(3) var<storage, read> tiles: array<vec4<u32>>;

struct VertexIn {
  @location(0) position: vec3<f32>,
  @location(1) uv: vec2<f32>,
  @location(2) tile: u32,
  @location(3) light: vec2<f32>,
  @location(4) shade: f32,
  @location(5) tint: vec3<f32>,
};

struct VertexOut {
  @builtin(position) clip: vec4<f32>,
  @location(0) rel: vec3<f32>,
  @location(1) uv: vec2<f32>,
  @location(2) @interpolate(flat) tile: u32,
  @location(3) light: vec2<f32>,
  @location(4) shade: f32,
  @location(5) tint: vec3<f32>,
};

// The texel size of one tile, in texels (TILE_SIDE in texture_atlas.rs).
const TILE_SIDE: f32 = 32.0;

// The alpha at which a cutout texel is kept (CUTOUT_ALPHA in renderer.rs).
const CUTOUT_ALPHA: f32 = 0.5;

// The light level of the brightest cell (MAX_LEVEL in light_map.rs).
const MAX_LEVEL: f32 = 15.0;

@vertex
fn vs_main(v: VertexIn) -> VertexOut {
  var out: VertexOut;
  let rel = v.position + draw.origin.xyz;
  out.clip = frame.proj * (frame.view * vec4<f32>(rel, 1.0));
  out.rel = rel;
  out.uv = v.uv;
  out.tile = v.tile;
  out.light = v.light;
  out.shade = v.shade;
  out.tint = v.tint;
  return out;
}

// The texel colour (rgb) and alpha, lit, shaded, and faded, before fog.
fn shade_texel(in: VertexOut) -> vec4<f32> {
  let info = tiles[in.tile];
  // Where a pixel covers more than one texel, the half sheet is read, so
  // far tiles do not sparkle (SHEET_LEVELS in gpu_atlas.rs, R556).
  let across = length(dpdx(in.uv)) * TILE_SIDE;
  let down = length(dpdy(in.uv)) * TILE_SIDE;
  let sheet = select(0u, 1u, max(across, down) > 1.0);
  let side = TILE_SIDE / f32(1u << sheet);
  let last = u32(side) - 1u;
  let tx = min(u32(clamp(in.uv.x, 0.0, 1.0) * side), last);
  let ty = min(u32(clamp(in.uv.y, 0.0, 1.0) * side), last);
  let texel = textureLoad(
    atlas,
    vec2<i32>(i32((info.x >> sheet) + tx), i32((info.y >> sheet) + ty)),
    i32(sheet)
  );
  var tint = vec3<f32>(1.0, 1.0, 1.0);
  if (info.z != 0u) {
    tint = in.tint;
  }
  let level = clamp(in.light, vec2<f32>(0.0), vec2<f32>(MAX_LEVEL));
  // Texel x is the sky level and texel y the block level (light_map.rs).
  let at = (vec2<f32>(level.y, level.x) + vec2<f32>(0.5)) / 16.0;
  let lift = textureSampleLevel(light_map, light_sampler, at, 0.0).rgb;
  let colour = texel.rgb * tint * lift * in.shade;
  let faded = mix(frame.fade_colour.rgb, colour, draw.origin.w);
  return vec4<f32>(faded, texel.a);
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
fn fs_opaque(in: VertexOut) -> @location(0) vec4<f32> {
  let c = shade_texel(in);
  return vec4<f32>(fog_mix(c.rgb, in.rel), 1.0);
}

@fragment
fn fs_cutout(in: VertexOut) -> @location(0) vec4<f32> {
  let c = shade_texel(in);
  if (c.a < CUTOUT_ALPHA) {
    discard;
  }
  return vec4<f32>(fog_mix(c.rgb, in.rel), 1.0);
}

@fragment
fn fs_translucent(in: VertexOut) -> @location(0) vec4<f32> {
  let c = shade_texel(in);
  return vec4<f32>(fog_mix(c.rgb, in.rel), c.a);
}
