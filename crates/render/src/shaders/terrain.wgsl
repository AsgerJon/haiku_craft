// Terrain: the section meshes of the world, lit, faded, and fogged, and
// the textured batches with the shimmer over enchanted items (R590).
//
// This follows the CPU path (renderer.rs texel_colour, land_look.rs and
// fog.rs) step for step: texel from the sheet by nearest sampling, tint when
// the tile is tinted, the light map at the vertex light levels, the face
// shade, the chunk fade toward the sky colour, the sky in the water, and the
// distance fog last.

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
// The evening, the showers, and the cells of the map of the clouds with
// their strength and their readiness. sky_constants.rs writes the figures of
// the look before this text, and twilight.wgsl, shower.wgsl and
// overhead.wgsl stand before it too. While the sky is plain nothing asks for
// them (R710, R713).
@group(0) @binding(1) var<uniform> twilight: Twilight;
@group(0) @binding(2) var<uniform> shower: Shower;
@group(0) @binding(3) var strengths: texture_2d<u32>;
@group(1) @binding(0) var<uniform> draw: Draw;
@group(2) @binding(0) var atlas: texture_2d<f32>;
@group(2) @binding(1) var light_map: texture_2d<f32>;
@group(2) @binding(2) var light_sampler: sampler;
@group(2) @binding(3) var<storage, read> tiles: array<vec4<u32>>;
// The light of the shimmer over items (GlintArt), for fs_textured alone.
@group(3) @binding(0) var glint: texture_2d<f32>;

// A packed vertex of a section (packed_faces.rs, R583) with the instance of
// the section (gpu_sections.rs).
struct SectionIn {
  // The steps of the position on each axis, and those of the shade.
  @location(0) place: vec4<u32>,
  // The steps of the texture coordinates.
  @location(1) uv: vec2<i32>,
  // The tile in 16 bits, then the block light and the sky light in 6 each,
  // and the way that a one-sided face looks in 3 (R683).
  @location(2) word: u32,
  @location(3) tint: vec4<f32>,
  // The corner of the section from the eye, and its fade.
  @location(4) section: vec4<f32>,
};

// A quad of a textured batch, with its values as they are: one instance for
// its six vertices (gpu_textured.rs, R648).
struct QuadIn {
  // The corners from the eye, around the quad.
  @location(0) a: vec3<f32>,
  @location(1) b: vec3<f32>,
  @location(2) c: vec3<f32>,
  @location(3) d: vec3<f32>,
  // The texture coordinates of two corners each.
  @location(4) uv_ab: vec4<f32>,
  @location(5) uv_cd: vec4<f32>,
  // With SHIMMER_BIT for an enchanted item.
  @location(6) tile: u32,
  @location(7) light: vec2<f32>,
  @location(8) shade: f32,
  @location(9) tint: vec3<f32>,
};

struct VertexOut {
  @builtin(position) clip: vec4<f32>,
  @location(0) rel: vec3<f32>,
  @location(1) uv: vec2<f32>,
  @location(2) @interpolate(flat) tile: u32,
  @location(3) light: vec2<f32>,
  @location(4) shade: f32,
  @location(5) tint: vec3<f32>,
  // How far the chunk has faded in, and 1 when the fog applies.
  @location(6) @interpolate(flat) amounts: vec2<f32>,
  // How far the rain clouds over the place have swollen, 0 to 1, or -1 for a
  // batch, which takes the light at the eye (shade_over in light_pair.rs,
  // R713).
  @location(7) shade_over: f32,
};

// One step of a packed position, 1 / 2048 of a block. The steps are powers
// of two and are multiplied with, so that no value is rounded.
const POSITION_STEP: f32 = 0.00048828125;

// How far below the corner of its section a packed position starts.
const POSITION_LOW: f32 = 8.0;

// One step of a packed texture coordinate, 1 / 8192 of a tile.
const UV_STEP: f32 = 0.0001220703125;

// The packed shade that stands for 1.
const SHADE_MAX: f32 = 65535.0;

// One step of a packed light level.
const LIGHT_STEP: f32 = 0.25;

// The first bit of the way that a one-sided face looks, in the word of the
// tile (SIDE_SHIFT in packed_faces.rs, R683).
const SIDE_SHIFT: u32 = 28u;

// A place outside of the view. A face with all its corners here is not
// drawn.
const NOWHERE: vec4<f32> = vec4<f32>(2.0, 2.0, 2.0, 1.0);

// The texel size of one tile, in texels (TILE_SIDE in texture_atlas.rs).
const TILE_SIDE: f32 = 32.0;

// The smallest sheet that is read (SHEET_LEVELS in gpu_atlas.rs, R582).
const LAST_SHEET: f32 = 4.0;

// The smallest sheet a cutout face reads. In a smaller one the holes of a
// thin plant would outweigh the plant, and it would vanish far away (R582).
const LAST_CUTOUT_SHEET: f32 = 2.0;

// The alpha at which a cutout texel is kept (CUTOUT_ALPHA in renderer.rs).
const CUTOUT_ALPHA: f32 = 0.5;

// The light level of the brightest cell (MAX_LEVEL in light_map.rs).
const MAX_LEVEL: f32 = 15.0;

// The tables of the light beside each other in light_map: where no cloud has
// gathered, under rain clouds, and at the eye. The last quarter is not read
// (gpu_light.rs, R713).
const DRY_LIGHT: f32 = 0.0;
const WET_LIGHT: f32 = 1.0;
const EYE_LIGHT: f32 = 2.0;

// The width of all of them in texels.
const LIGHT_WIDE: f32 = 64.0;

// The last word of a tile: the surface of an End Portal, and the upper face
// of water (gpu_atlas.rs, R662, R713).
const PORTAL_TILE: u32 = 1u;
const WATER_TILE: u32 = 2u;

// The bit of a tile that says that the shimmer lies over it (SHIMMER_BIT in
// gpu_textured.rs).
const SHIMMER_BIT: u32 = 0x80000000u;

// The texels on each side of the shimmer (GLINT_SIDE in glint_art.rs).
const GLINT_SIDE: u32 = 256u;

// Its texels over the width of a tile (TILE_GLINT in world_glint.rs).
const TILE_GLINT: f32 = 64.0;

// The blocks after which the specks of an End Portal repeat: the side of a
// section, so that they run on over its edges (SECTION_SIZE; R662).
const PORTAL_SPAN: f32 = 16.0;

// The colour behind the specks: nearly black.
const PORTAL_VOID: vec3<f32> = vec3<f32>(0.008, 0.016, 0.03);

// How many of 256 places in a layer have a speck.
const PORTAL_SPECKS: u32 = 9u;

// The mean colour of a layer, for where its specks are smaller than a pixel:
// the mean of the four colours by the share and the mean strength of specks.
const PORTAL_SHINE: vec3<f32> = vec3<f32>(0.0059, 0.0148, 0.0151);

// The number of layers.
const PORTAL_LAYERS: u32 = 7u;

// Whether the eye is on the inner side of a face that is seen from its
// outer side alone (Rasterizer::sees, R683). `side` is the way that the face
// looks, as `side_code` in packed_faces.rs numbers it: 1 to 6 for down, up,
// north, south, west and east, and 0 for a face that is seen from both
// sides. `rel` is a corner of the face from the eye. All corners lie in one
// plane across that way, so they all get the same answer.
fn turned_away(side: u32, rel: vec3<f32>) -> bool {
  if (side == 0u) {
    return false;
  }
  var along = rel.y;
  if (side > 4u) {
    along = rel.x;
  } else if (side > 2u) {
    along = rel.z;
  }
  // The even ones look toward the positive end of their axis.
  if ((side & 1u) == 0u) {
    along = -along;
  }
  return along <= 0.0;
}

@vertex
fn vs_section(v: SectionIn) -> VertexOut {
  var out: VertexOut;
  let local =
    vec3<f32>(v.place.xyz) * POSITION_STEP - vec3<f32>(POSITION_LOW);
  let rel = local + v.section.xyz;
  out.clip = frame.proj * (frame.view * vec4<f32>(rel, 1.0));
  if (turned_away((v.word >> SIDE_SHIFT) & 7u, rel)) {
    out.clip = NOWHERE;
  }
  out.rel = rel;
  out.uv = vec2<f32>(v.uv) * UV_STEP;
  out.tile = v.word & 0xffffu;
  let levels = vec2<u32>((v.word >> 16u) & 63u, (v.word >> 22u) & 63u);
  out.light = vec2<f32>(levels) * LIGHT_STEP;
  out.shade = f32(v.place.w) / SHADE_MAX;
  out.tint = v.tint.rgb;
  out.amounts = vec2<f32>(v.section.w, 1.0);
  out.shade_over = 0.0;
  if (shower.state.y > 0.0) {
    // A little inside of the shower, as deep as the rain begins (R713).
    out.shade_over = swell_of(depth_of(ready_over(rel)) - FALL_FROM);
  }
  return out;
}

@vertex
fn vs_main(@builtin(vertex_index) index: u32, q: QuadIn) -> VertexOut {
  var out: VertexOut;
  // The corner of each vertex: the two triangles of the quad (CORNER_ORDER
  // in gpu_pipeline.rs, R648).
  var order = array<u32, 6>(0u, 1u, 2u, 0u, 2u, 3u);
  var places = array<vec3<f32>, 4>(q.a, q.b, q.c, q.d);
  var uvs = array<vec2<f32>, 4>(
    q.uv_ab.xy, q.uv_ab.zw, q.uv_cd.xy, q.uv_cd.zw
  );
  let corner = order[index];
  let rel = places[corner] + draw.origin.xyz;
  out.clip = frame.proj * (frame.view * vec4<f32>(rel, 1.0));
  out.rel = rel;
  out.uv = uvs[corner];
  out.tile = q.tile;
  out.light = q.light;
  out.shade = q.shade;
  out.tint = q.tint;
  out.amounts = vec2<f32>(draw.origin.w, draw.flags.x);
  out.shade_over = -1.0;
  return out;
}

// The light at the levels `level`, block and sky, in the table `table`.
fn light_in(table: f32, level: vec2<f32>) -> vec3<f32> {
  // Texel x is the sky level and texel y the block level (light_map.rs).
  let across = (level.y + 0.5 + table * 16.0) / LIGHT_WIDE;
  let at = vec2<f32>(across, (level.x + 0.5) / 16.0);
  return textureSampleLevel(light_map, light_sampler, at, 0.0).rgb;
}

// The light at the levels `level` under the clouds over a place, as
// `shade_over` of VertexOut has them (LightPair::sample, R713). One sample
// where no cloud has gathered.
fn light_at(level: vec2<f32>, shade_over: f32) -> vec3<f32> {
  if (shade_over < -0.5) {
    return light_in(EYE_LIGHT, level);
  }
  let dry = light_in(DRY_LIGHT, level);
  if (shade_over <= 0.0) {
    return dry;
  }
  return mix(dry, light_in(WET_LIGHT, level), shade_over);
}

// The colour that a new section fades in from at a place `rel` from the eye:
// that of the frame, or in an evening that of the sky behind it, or it would
// flash up pale (LandLook::lit, R713). Nothing is asked for a section that
// is all there.
fn new_colour(rel: vec3<f32>, there: f32) -> vec3<f32> {
  if (there >= 1.0 || twilight.zenith.w <= 0.0) {
    return frame.fade_colour.rgb;
  }
  let dir = rel / max(length(rel), 0.001);
  return fog_behind(frame.fade_colour.rgb, dir);
}

// How open the sky is over a fragment: the level of its light there over 15.
fn open_at(in: VertexOut) -> f32 {
  return clamp(in.light.y / MAX_LEVEL, 0.0, 1.0);
}

// The texel colour (rgb) and alpha, lit, shaded, and faded, before fog. The
// texel comes from sheet `smallest` or a larger one.
fn shade_texel(in: VertexOut, smallest: f32) -> vec4<f32> {
  let info = tiles[in.tile];
  // The first sheet in which a pixel covers no more than one texel is read,
  // so far tiles do not sparkle while the view moves (R556, R582).
  let across = length(dpdx(in.uv)) * TILE_SIDE;
  let down = length(dpdy(in.uv)) * TILE_SIDE;
  let covered = max(max(across, down), 1.0);
  let sheet = u32(clamp(ceil(log2(covered)), 0.0, smallest));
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
  let lift = light_at(level, in.shade_over);
  let colour = texel.rgb * tint * lift * in.shade;
  let before = new_colour(in.rel, in.amounts.x);
  let faded = mix(before, colour, in.amounts.x);
  return vec4<f32>(faded, texel.a);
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

// The colour after the distance fog, when `fog` says that it applies. `open`
// is how open the sky is there, by which it takes the air of an evening.
fn fog_mix(
  colour: vec3<f32>,
  rel: vec3<f32>,
  fog: f32,
  open: f32,
) -> vec3<f32> {
  if (fog < 0.5) {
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
  // In an evening, unless the fog has a ramp of its own, the land goes
  // behind a thin violet air into the sky behind it (Fog::over, R713).
  if (twilight.zenith.w > 0.0 && frame.fog_flags.x < 0.5) {
    let dir = rel / max(length(rel), 0.001);
    let away = cylinder / frame.fog_ramp.y;
    let fog_colour = frame.fog_colour.rgb;
    return evening_fog(colour, fog_colour, dir, away, amount, open);
  }
  return mix(colour, fog_toward(rel), amount);
}

// A number whose bits are mixed up from those of `v`.
fn scramble(v: u32) -> u32 {
  let s = v * 747796405u + 2891336453u;
  let w = ((s >> ((s >> 28u) + 4u)) ^ s) * 277803737u;
  return (w >> 22u) ^ w;
}

// The colour of the surface of an End Portal: a window into deep space
// (L6225; the playtest of 28 December 2026, 10; R662). `place` is the place
// on the surface in its section, in blocks, `rel` that place from the eye,
// and `pixel` the blocks of the surface that a pixel covers.
//
// Below the surface lie layers of square specks, each deeper than the one
// before. What a pixel shows of a layer is where the line from the eye
// meets it, so the layers shift against each other as the eye moves. Each
// drifts its own way, by whole spans in the time after which
// `fade_colour.w` starts again from 0, so nothing ever jumps.
fn portal_colour(
  place: vec2<f32>,
  rel: vec3<f32>,
  pixel: f32
) -> vec3<f32> {
  // Of each layer: its depth in blocks, its places along a block, and its
  // drift across and along, in spans.
  var layers = array<vec4<f32>, 7>(
    vec4<f32>(0.15, 16.0, 1.0, -1.0),
    vec4<f32>(0.6, 16.0, -2.0, 1.0),
    vec4<f32>(1.5, 8.0, 1.0, 3.0),
    vec4<f32>(3.0, 8.0, -3.0, -1.0),
    vec4<f32>(6.0, 4.0, 4.0, -2.0),
    vec4<f32>(12.0, 4.0, -5.0, 3.0),
    vec4<f32>(24.0, 2.0, 6.0, 7.0)
  );
  var hues = array<vec3<f32>, 4>(
    vec3<f32>(0.10, 0.62, 0.55),
    vec3<f32>(0.14, 0.60, 0.32),
    vec3<f32>(0.10, 0.34, 0.80),
    vec3<f32>(0.66, 0.94, 0.88)
  );
  let steep = 1.0 / max(abs(rel.y), 0.06 * length(rel));
  var colour = PORTAL_VOID;
  for (var i = 0u; i < PORTAL_LAYERS; i++) {
    let layer = layers[i];
    let beyond = layer.x * steep;
    let drift = layer.zw * (frame.fade_colour.w * PORTAL_SPAN);
    let grid = floor((place + rel.xz * beyond + drift) * layer.y);
    let count = PORTAL_SPAN * layer.y;
    let cell = vec2<u32>(grid - count * floor(grid / count));
    let dice = scramble(cell.x + scramble(cell.y + scramble(i)));
    var speck = vec3<f32>(0.0);
    if ((dice & 255u) < PORTAL_SPECKS) {
      let strength = 0.35 + 0.65 * f32((dice >> 8u) & 255u) / 255.0;
      speck = hues[(dice >> 16u) & 3u] * strength;
    }
    // Specks smaller than a pixel are an even shine, or they would sparkle.
    let covered = pixel * (1.0 + beyond) * layer.y;
    let sharp = clamp(2.0 - covered, 0.0, 1.0);
    let near = 1.0 - 0.08 * f32(i);
    colour += mix(PORTAL_SHINE, speck, sharp) * near;
  }
  return min(colour, vec3<f32>(1.0));
}

@fragment
fn fs_opaque(in: VertexOut) -> @location(0) vec4<f32> {
  let c = shade_texel(in, LAST_SHEET);
  var colour = c.rgb;
  let pixel = max(length(dpdx(in.uv)), length(dpdy(in.uv)));
  // The last word of a tile says that it is the surface of an End Portal
  // (gpu_atlas.rs). Its tint is its place in 255ths of a block.
  if (tiles[in.tile].w == PORTAL_TILE) {
    let deep = portal_colour(in.tint.xy * 255.0, in.rel, pixel);
    colour = mix(new_colour(in.rel, in.amounts.x), deep, in.amounts.x);
  }
  let seen = fog_mix(colour, in.rel, in.amounts.y, open_at(in));
  return vec4<f32>(seen, 1.0);
}

@fragment
fn fs_cutout(in: VertexOut) -> @location(0) vec4<f32> {
  let c = shade_texel(in, LAST_CUTOUT_SHEET);
  if (c.a < CUTOUT_ALPHA) {
    discard;
  }
  let seen = fog_mix(c.rgb, in.rel, in.amounts.y, open_at(in));
  return vec4<f32>(seen, 1.0);
}

// The upper face of water shows the sky of an evening, or the grey of a shut
// sky, before the fog, and is less clear by as much (LandLook::clear, R713).
@fragment
fn fs_translucent(in: VertexOut) -> @location(0) vec4<f32> {
  let c = shade_texel(in, LAST_SHEET);
  let open = open_at(in);
  var colour = c.rgb;
  var alpha = c.a;
  let sky_shows = max(twilight.zenith.w, twilight.sun.w) > 0.0;
  if (sky_shows && tiles[in.tile].w == WATER_TILE) {
    let dir = in.rel / max(length(in.rel), 0.001);
    let face = water_face(colour, frame.fog_colour.rgb, dir, open);
    colour = face.rgb;
    alpha = mix(alpha, 1.0, face.a);
  }
  return vec4<f32>(fog_mix(colour, in.rel, in.amounts.y, open), alpha);
}

// The textured batches: as the cutout layer, with the light of the shimmer
// over what is enchanted, by its place on the tile. It is added before the
// fog, which takes it too (WorldGlint::over_tile, R590).
@fragment
fn fs_textured(in: VertexOut) -> @location(0) vec4<f32> {
  var face = in;
  face.tile = in.tile & ~SHIMMER_BIT;
  let c = shade_texel(face, LAST_CUTOUT_SHEET);
  if (c.a < CUTOUT_ALPHA) {
    discard;
  }
  var colour = c.rgb;
  if (face.tile != in.tile) {
    let spot =
      clamp(in.uv, vec2<f32>(0.0), vec2<f32>(1.0)) * TILE_GLINT;
    let place = vec2<u32>(floor(spot + frame.fog_flags.zw));
    let within = vec2<i32>(place % vec2<u32>(GLINT_SIDE));
    let light = textureLoad(glint, within, 0);
    colour = min(colour + light.rgb, vec3<f32>(1.0));
  }
  let seen = fog_mix(colour, in.rel, in.amounts.y, open_at(in));
  return vec4<f32>(seen, 1.0);
}
