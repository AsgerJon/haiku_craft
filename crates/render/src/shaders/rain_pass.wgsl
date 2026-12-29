// Rain: the pass that lays the falling rain and the rainbow over the land
// (R710). What a ray meets of them is in rain.wgsl, which stands before this
// text with the figures of sky_constants.rs, twilight.wgsl, shower.wgsl and
// cloud_base.wgsl.
//
// Group 0 is that of the clouds (gpu_clouds.rs), of which this pass reads
// all but the haze. The blend is theirs too, and no depth is written.

@group(0) @binding(0) var<uniform> cloud: CloudFrame;
@group(0) @binding(1) var strengths: texture_2d<u32>;
@group(0) @binding(2) var lumps: texture_2d<u32>;
@group(0) @binding(4) var<uniform> twilight: Twilight;
@group(0) @binding(5) var<uniform> shower: Shower;
@group(1) @binding(0) var land_depth: texture_depth_2d;
// How dry a chunk is, 0 or 1, and from which height it snows there, for 64
// by 64 chunks with the eye in the middle (RainClimate).
@group(1) @binding(1) var climate: texture_2d<f32>;

// How dry a place is and from which height it snows there. `from_eye` is in
// blocks.
fn climate_at(from_eye: vec2<f32>) -> vec2<f32> {
  let at = vec2<i32>(floor(from_eye / 16.0)) + vec2<i32>(32);
  let inside = clamp(at, vec2<i32>(0), vec2<i32>(63));
  return textureLoad(climate, inside, 0).xy;
}

// The full-screen triangle: three vertices cover the whole target.
@vertex
fn vs_rain(
  @builtin(vertex_index) index: u32,
) -> @builtin(position) vec4<f32> {
  let x = f32(i32(index & 1u) * 4 - 1);
  let y = f32(i32(index >> 1u) * 4 - 1);
  return vec4<f32>(x, y, 0.0, 1.0);
}

@fragment
fn fs_rain(
  @builtin(position) frag: vec4<f32>,
) -> @location(0) vec4<f32> {
  // The ray and the distance of the land, as in fs_clouds.
  let nx = frag.x / cloud.view.x * 2.0 - 1.0;
  let ny = 1.0 - frag.y / cloud.view.y * 2.0;
  let ray = cloud.forward.xyz
    + cloud.right.xyz * (nx * cloud.right.w)
    + cloud.up.xyz * (ny * cloud.up.w);
  let stretch = length(ray);
  let dir = ray / stretch;
  let ground = length(dir.xz);
  let depth = textureLoad(land_depth, vec2<i32>(frag.xy), 0);
  var land = OPEN_SKY;
  if (depth > 0.0) {
    land = cloud.forward.w * stretch / depth;
  }
  // Land that has gone into the fog shows the rain that falls behind it.
  let part = melted(dir, ground, land);
  if (part >= 1.0) {
    land = OPEN_SKY;
  }
  var c = rain_before(dir, ground, land);
  if (part > 0.0 && part < 1.0) {
    c = mix(c, rain_before(dir, ground, OPEN_SKY), part);
  }
  if (c.a <= 0.0) {
    discard;
  }
  return c;
}
