// Clouds: the cumulus clouds and the haze, laid over the finished land
// (R587).
//
// This follows CloudRays in cloud_rays.rs step by step, over the tables of
// the same CloudMap, so both ways of drawing give the same picture.
// sky_constants.rs writes the figures of the look before this text, from
// those of the processor's way, and gpu_cloud_uniform.rs fills the frame.
// Then stand twilight.wgsl, shower.wgsl, cloud_base.wgsl, which has struct
// CloudFrame and what reads the map, and cloud_light.wgsl, which has the
// light of the low sun, the shade of the rain and the shafts (R710, R714).
//
// The pass runs over the depth of the land, of which it reads a copy. Land
// ends the ray, so land before a cloud covers it and a cloud before land
// covers the land. Where the clouds hide half of what is behind them the
// pixel takes their depth, and what is drawn later, as ice on a mountain
// or an outline, is hidden by them too.
//
// Distances are in blocks from the eye, and -1 stands for none. Colours go
// from 0 to 1, and those of a veil are multiplied by their share already.

@group(0) @binding(0) var<uniform> cloud: CloudFrame;
@group(0) @binding(1) var strengths: texture_2d<u32>;
@group(0) @binding(2) var lumps: texture_2d<u32>;
@group(0) @binding(3) var haze_map: texture_2d<u32>;
// The evening and the weather. While the sky is plain nothing asks for them.
@group(0) @binding(4) var<uniform> twilight: Twilight;
@group(0) @binding(5) var<uniform> shower: Shower;
@group(1) @binding(0) var land_depth: texture_depth_2d;

// No distance.
const NONE: f32 = -1.0;

// The axis along which a ray came into its square: none on the first one.
const CROSSED_NONE: u32 = 0u;
const CROSSED_X: u32 = 1u;
const CROSSED_Z: u32 = 2u;

// What the clouds and the haze lay over one pixel (CloudVeil).
struct Veil {
  colour: vec3<f32>,
  // The share of the picture behind that is hidden.
  share: f32,
  // The share of the ray the clouds have taken. At 1 the ray ends.
  taken: f32,
  // Where the ray first entered a cloud.
  entry: f32,
  // Where the clouds came to hide half of what is behind them.
  halfway: f32,
}

struct CloudOut {
  @location(0) colour: vec4<f32>,
  @builtin(frag_depth) depth: f32,
}

// The full-screen triangle: three vertices cover the whole target.
@vertex
fn vs_clouds(
  @builtin(vertex_index) index: u32,
) -> @builtin(position) vec4<f32> {
  let x = f32(i32(index & 1u) * 4 - 1);
  let y = f32(i32(index >> 1u) * 4 - 1);
  return vec4<f32>(x, y, 0.0, 1.0);
}

// The haze of one cell of its map, as a byte.
fn haze_cell(cell: vec2<i32>) -> f32 {
  let at = cell & vec2<i32>(HAZE_CELLS - 1);
  return f32(textureLoad(haze_map, at, 0).x);
}

// How thick the haze is over a place of the map in blocks, from 0 to 1,
// mixed from the four nearest cells (CloudMap::haze).
fn haze_at(place: vec2<f32>) -> f32 {
  let spot = place / HAZE_BLOCKS - vec2<f32>(0.5);
  let first = floor(spot);
  let part = spot - first;
  let cell = vec2<i32>(first);
  let north = mix(
    haze_cell(cell),
    haze_cell(cell + vec2<i32>(1, 0)),
    part.x
  );
  let south = mix(
    haze_cell(cell + vec2<i32>(0, 1)),
    haze_cell(cell + vec2<i32>(1, 1)),
    part.x
  );
  return mix(north, south, part.y) / 255.0;
}

// The share that the eye sees of what begins so far before it: all of it
// under the open sky, and in the dark only what is far away
// (CloudRays::shown).
fn shown_from(start: f32) -> f32 {
  let far = smoothstep(SHELTER_START, SHELTER_END, start);
  return cloud.eye.w + (1.0 - cloud.eye.w) * far;
}

// The face through which a ray came into a column of cloud (face_of), by
// its code in cloud_light.wgsl: the top when it sank in from above, else
// the side it crossed last, or on its first square the underside, unless
// it came from over the layer.
fn face_code(crossed: u32, sinks_in: bool, dir: vec3<f32>) -> u32 {
  if (sinks_in || (crossed == CROSSED_NONE && dir.y < 0.0)) {
    return FACE_TOP;
  }
  if (crossed == CROSSED_X) {
    if (dir.x > 0.0) {
      return FACE_WEST;
    }
    return FACE_EAST;
  }
  if (crossed == CROSSED_Z) {
    return FACE_ACROSS;
  }
  return FACE_UNDER;
}

// The colour of a face in clear weather (CloudSky::tone). A cloud over
// MOST_RISE blocks has that of one of MOST_RISE.
fn face_tone(face: u32, rise: f32) -> vec3<f32> {
  let high = min(rise / MOST_RISE, 1.0);
  if (face == FACE_TOP) {
    return mix(cloud.top_low.rgb, cloud.top_high.rgb, high);
  }
  if (face == FACE_WEST) {
    return cloud.west.rgb;
  }
  if (face == FACE_EAST) {
    return cloud.east.rgb;
  }
  if (face == FACE_ACROSS) {
    return cloud.across.rgb;
  }
  return mix(cloud.under_thin.rgb, cloud.under_thick.rgb, high);
}

// A veil with one more stretch of cloud behind those it has. The stretch
// would take `gain` of the ray, or as much as is left, and `strength` of
// that is seen (CloudVeil::add).
fn added(
  veil: Veil,
  stretch: vec2<f32>,
  gain: f32,
  strength: f32,
  tone: vec3<f32>,
) -> Veil {
  var sum = veil;
  if (sum.entry < 0.0) {
    sum.entry = stretch.x;
  }
  let own = min(gain, 1.0 - sum.taken) * strength;
  if (sum.halfway < 0.0 && sum.share + own >= HALF_SHARE) {
    let part = (HALF_SHARE - sum.share) / (gain * strength);
    sum.halfway = stretch.x + (stretch.y - stretch.x) * part;
  }
  sum.colour = sum.colour + tone * own;
  sum.share = sum.share + own;
  sum.taken = min(sum.taken + gain, 1.0);
  return sum;
}

// The cumulus clouds with their bodies along a unit direction, which goes
// `ground` blocks over the ground for each block (CloudRays::heaps). `mist`
// is the colour of the haze and of the inside of a cloud along it.
//
// The walk (CloudWalk) goes from square to square in whole cells: lumps of
// 8 by 8 cells, which a ray over all the clouds of one crosses in one
// step, and the cells of the lumps where it does not. The longest of a
// million flat rays took 263 steps between the towers of a storm, and
// MOST_STEPS is over that.
//
// How high the clouds reach and how far one sees inside of one are those of
// the weather: MOST_RISE and INNER_BLOCKS while nothing has gathered.
fn heaps(
  dir: vec3<f32>,
  ground: f32,
  end: f32,
  mist: vec3<f32>,
) -> Veil {
  var veil = Veil(vec3<f32>(0.0), 0.0, 0.0, NONE, NONE);
  let height = cloud.eye.z;
  let span = layer_span(dir.y, 0.0, shower.levels.w, end);
  if (span.x >= span.y) {
    return veil;
  }
  let stop = span.y;
  let start = cloud.eye.xy;
  let slope = dir.xz / CELL_BLOCKS;
  // The distance to the far edge of a square along each axis is
  // (edge - start) * turns + never.
  let moves = abs(slope) > vec2<f32>(STILL);
  let turns = select(vec2<f32>(0.0), vec2<f32>(1.0) / slope, moves);
  let never = select(vec2<f32>(OPEN_SKY), vec2<f32>(0.0), moves);
  let onward = slope > vec2<f32>(0.0);
  let ahead = select(vec2<i32>(0), vec2<i32>(1), onward);
  let lump = vec2<i32>(-LUMP_CELLS);
  var t = span.x;
  var cell = vec2<i32>(floor(start + slope * t));
  var side = LUMP_CELLS;
  var crossed = CROSSED_NONE;
  // The stretch of cloud the ray is in: where it began, the colour of the
  // face there, and where the last cell of it ended.
  var entry = t;
  var tone = mist;
  var last = NONE;
  for (var i = 0u; i < MOST_STEPS; i = i + 1u) {
    let low = cell & vec2<i32>(-side);
    let edge = vec2<f32>(low + ahead * side);
    let reach = (edge - start) * turns + never;
    let next = clamp(min(reach.x, reach.y), t, stop);
    let rise = rise_at(cell, side);
    let y0 = height + dir.y * t;
    let y1 = height + dir.y * next;
    if (rise > 0.0 && min(y0, y1) < rise) {
      if (side > 1) {
        side = 1;
        continue;
      }
      // The part of the way through the cell that is under its top.
      let top = (rise - height) / dir.y;
      let sinks_in = dir.y < 0.0 && y0 > rise;
      var into = t;
      if (sinks_in) {
        into = clamp(top, t, next);
      }
      var until = next;
      if (dir.y > 0.0 && y1 > rise) {
        until = clamp(top, into, next);
      }
      if (into > last) {
        entry = into;
        let face = face_code(crossed, sinks_in, dir);
        let own = face_tone(face, rise);
        tone = cloud_tone(own, face, cell, dir, rise, entry);
      }
      let nearness = min(entry / NEAR_BLOCKS, 1.0);
      let softness = mix(shower.view.y, RIM_BLOCKS, nearness);
      veil = added(
        veil,
        vec2<f32>(into, until),
        (until - into) / softness * shown_from(entry),
        far_share(entry * ground),
        mix(mist, tone, nearness)
      );
      last = until;
      if (veil.taken >= 1.0) {
        break;
      }
    }
    if (next >= stop) {
      break;
    }
    // Along the axis that is crossed the next cell is known. Across it, a
    // step over a lump looks the cell up, held to the lump.
    let before = cell;
    let seen = clamp(
      vec2<i32>(floor(start + slope * next)),
      low,
      low + vec2<i32>(side - 1)
    );
    let beyond = select(
      low - vec2<i32>(1),
      low + vec2<i32>(side),
      onward
    );
    if (reach.x <= reach.y) {
      cell = vec2<i32>(beyond.x, seen.y);
      crossed = CROSSED_X;
    } else {
      cell = vec2<i32>(seen.x, beyond.y);
      crossed = CROSSED_Z;
    }
    if (any((cell & lump) != (before & lump))) {
      side = LUMP_CELLS;
    }
    t = next;
  }
  return veil;
}

// The colour of a flat patch on a cell (CloudRays::patch_tone): white, and
// in rain darker, as an underside is from below and as a top from above. In
// the evening it has the mean light of both sides of the sky.
fn patch_tone(cell: vec2<i32>) -> vec3<f32> {
  var c = cloud.top_high.rgb;
  var k = 1.0;
  if (shower.state.y > 0.0) {
    var face = FACE_UNDER;
    if (cloud.eye.z > 0.0) {
      face = FACE_TOP;
    }
    let rain = under_rain(face, cloud_bytes(cell, 1), 0.0);
    k = mix(1.0, rain.x, rain.y);
    c = c * k;
  }
  let level = twilight.zenith.w;
  if (level > 0.0) {
    let full = mix(twilight.lit_far.rgb, twilight.lit_near.rgb, 0.5);
    let shade = mix(twilight.shade_far.rgb, twilight.shade_near.rgb, 0.5);
    let deep = shade * mix(SHADE_LEAST, 1.0, k);
    c = mix(c, light_mix(deep, full, k * k), level);
  }
  return c;
}

// The cumulus clouds as flat patches at y 192, thin close to the eye and
// close before the land (CloudRays::patches).
fn patches(dir: vec3<f32>, ground: f32, end: f32, land: f32) -> Veil {
  let veil = Veil(vec3<f32>(0.0), 0.0, 0.0, NONE, NONE);
  if (abs(dir.y) < STILL) {
    return veil;
  }
  let at = -cloud.eye.z / dir.y;
  if (at <= 0.0 || at >= end) {
    return veil;
  }
  let place = cloud.eye.xy + dir.xz * (at / CELL_BLOCKS);
  let cell = vec2<i32>(floor(place));
  if (rise_at(cell, 1) <= 0.0) {
    return veil;
  }
  let nearness = min(at / NEAR_BLOCKS, 1.0) * shown_from(at);
  let clear = min((land - at) / RIM_BLOCKS, 1.0);
  return added(
    veil,
    vec2<f32>(at, at),
    nearness * clear,
    far_share(at * ground),
    patch_tone(cell)
  );
}

// The haze a ray meets between two distances, as a multiple of what a ray
// straight up does (CloudRays::haze_met).
fn haze_met(slope: f32, start: f32, stop: f32) -> f32 {
  let low = cloud.eye.z + slope * start;
  if (abs(slope) < LEVEL_SLOPE) {
    let off = low / HAZE_HALF;
    let dense = 1.5 / (2.0 * HAZE_HALF) * max(1.0 - off * off, 0.0);
    return dense * (stop - start);
  }
  let high = cloud.eye.z + slope * stop;
  let crossed = smoothstep(-HAZE_HALF, HAZE_HALF, high)
    - smoothstep(-HAZE_HALF, HAZE_HALF, low);
  return abs(crossed) / abs(slope);
}

// The share of the sky that a stretch of haze hides, when haze of the
// multiple 1 hides `hidden` of it.
fn haze_share(hidden: f32, met: f32) -> f32 {
  if (met <= 0.0) {
    return 0.0;
  }
  return 1.0 - pow(1.0 - hidden, met);
}

// The share of the sky that the haze of a place of the map in blocks hides,
// straight up (CloudRays::hidden): more of it where the clouds gather.
// `thick` is how thick the haze of clear weather is there.
fn hidden_at(place: vec2<f32>, thick: f32) -> f32 {
  let own = mix(cloud.haze.x, cloud.haze.y, thick);
  if (shower.state.y <= 0.0) {
    return own;
  }
  let cell = vec2<i32>(floor(place / CELL_BLOCKS));
  let swell = swell_of(depth_of(cloud_bytes(cell, 1).y));
  return own + (1.0 - own) * RAIN_SHEET * swell;
}

// The clouds with the haze of the colour `mist` before and behind them
// (CloudRays::with_haze, CloudVeil::between).
fn with_haze(
  clouds: Veil,
  dir: vec3<f32>,
  ground: f32,
  end: f32,
  mist: vec3<f32>,
) -> Veil {
  let span = layer_span(dir.y, -HAZE_HALF, HAZE_HALF, end);
  if (span.x >= span.y) {
    return clouds;
  }
  // The map is read once: where the ray crosses y 192, or as near to that
  // as it comes in the part that it sees best.
  let seen = min(span.y, span.x + HAZE_SLANT * 2.0 * HAZE_HALF);
  var middle = span.x;
  if (abs(dir.y) >= STILL) {
    middle = clamp(-cloud.eye.z / dir.y, span.x, seen);
  }
  let place = cloud.eye.xy * CELL_BLOCKS + dir.xz * middle;
  // Before an eye outside of the layer the haze of the map thins out
  // toward the horizon, where it would end in a line.
  let off = cloud.eye.z / HAZE_HALF;
  let about = max(1.0 - off * off, 0.0);
  let steep = smoothstep(0.0, HAZE_LEVEL, abs(dir.y));
  let level = about + (1.0 - about) * steep;
  let thick = haze_at(place) * level;
  let hidden = hidden_at(place, thick) * shown_from(span.x);
  if (hidden <= 0.0) {
    return clouds;
  }
  let whole = min(haze_met(dir.y, span.x, span.y), HAZE_SLANT);
  var before = whole;
  if (clouds.entry >= 0.0) {
    let until = clamp(clouds.entry, span.x, span.y);
    before = min(haze_met(dir.y, span.x, until), HAZE_SLANT);
  }
  let reached = far_share(middle * ground);
  let front = reached * haze_share(hidden, before);
  let back = reached * haze_share(hidden, whole - before);
  let behind = back * (1.0 - clouds.share);
  var veil = clouds;
  veil.colour =
    (clouds.colour + mist * behind) * (1.0 - front) + mist * front;
  veil.share = 1.0 - (1.0 - front) * (1.0 - clouds.share) * (1.0 - back);
  return veil;
}

// The colour of the haze and of the inside of a cloud along a unit
// direction, which goes `ground` blocks over the ground for each block
// (CloudRays::mist). It is that of the frame by day and at night without
// weather, and then nothing is read.
fn mist_along(dir: vec3<f32>, ground: f32) -> vec3<f32> {
  let own = cloud.mist.rgb;
  if (twilight.zenith.w <= 0.0 && shower.state.y <= 0.0) {
    return own;
  }
  var ready = 0.0;
  if (shower.state.y > 0.0) {
    // The cell where the ray meets y 192, or the one over the eye.
    var way = 0.0;
    if (abs(dir.y) >= STILL) {
      let most = FAR_END / max(ground, STILL);
      way = clamp(-cloud.eye.z / dir.y, 0.0, most);
    }
    let place = cloud.eye.xy + dir.xz * (way / CELL_BLOCKS);
    ready = cloud_bytes(vec2<i32>(floor(place)), 1).y;
  }
  return cloud_mist(own, dir, ready);
}

// What the clouds and the haze of the colour `mist` lay over what is at
// the distance `land` along a unit direction, which goes `ground` blocks
// over the ground for each block (CloudRays::cast).
fn veil_before(
  dir: vec3<f32>,
  ground: f32,
  land: f32,
  mist: vec3<f32>,
) -> Veil {
  var end = land;
  if (ground > STILL) {
    end = min(land, FAR_END / ground);
  }
  var veil: Veil;
  if (cloud.view.z > 0.5) {
    veil = heaps(dir, ground, end, mist);
  } else {
    veil = patches(dir, ground, end, land);
  }
  return with_haze(veil, dir, ground, end, mist);
}

@fragment
fn fs_clouds(@builtin(position) frag: vec4<f32>) -> CloudOut {
  let nx = frag.x / cloud.view.x * 2.0 - 1.0;
  let ny = 1.0 - frag.y / cloud.view.y * 2.0;
  // The ray is as long as a view depth of one block takes (pixel_ray).
  let ray = cloud.forward.xyz
    + cloud.right.xyz * (nx * cloud.right.w)
    + cloud.up.xyz * (ny * cloud.up.w);
  let stretch = length(ray);
  let dir = ray / stretch;
  let depth = textureLoad(land_depth, vec2<i32>(frag.xy), 0);
  // Depth is reversed: the near plane over the view depth, 0 for the sky.
  let near = cloud.forward.w;
  var land = OPEN_SKY;
  if (depth > 0.0) {
    land = near * stretch / depth;
  }
  let ground = length(dir.xz);
  // Land that has melted into the sky is no end of the clouds behind it, and
  // land that has in part hides that much less of them (CloudRays::cast_past
  // and CloudVeil::toward, R617).
  let part = melted(dir, ground, land);
  if (part >= 1.0) {
    land = OPEN_SKY;
  }
  let mist = mist_along(dir, ground);
  var veil = veil_before(dir, ground, land, mist);
  if (part > 0.0 && part < 1.0) {
    let behind = veil_before(dir, ground, OPEN_SKY, mist);
    veil.colour = mix(veil.colour, behind.colour, part);
    veil.share = mix(veil.share, behind.share, part);
  }
  // The shafts of light lie over the open sky, behind the clouds, and over
  // land as far as it has melted into the sky (CloudRays::with_shafts).
  var bare = part;
  if (land >= OPEN_SKY) {
    bare = 1.0;
  }
  if (twilight.zenith.w > 0.0 && bare > 0.0 && veil.share < 1.0
    && cloud.eye.z < 0.0) {
    let shaft = shafts(dir);
    let own = shaft.w * bare * (1.0 - veil.share);
    veil.colour = veil.colour + shaft.rgb * own;
    veil.share = veil.share + own;
  }
  if (veil.share <= 0.0) {
    discard;
  }
  var shown = depth;
  if (veil.halfway >= 0.0) {
    shown = near * stretch / max(veil.halfway, near * stretch);
  }
  return CloudOut(vec4<f32>(veil.colour, veil.share), shown);
}
