// The GPU sky: gradient, horizon glow, sun, moon, clouds, and stars.
//
// This mirrors SkyRenderer::draw in sky_renderer.rs (Spec 1.8.1 and
// 13.1.5). gpu_sky.rs prepends the 64-bit constants KEY_X, KEY_Z,
// MIX_MUL_A, and MIX_MUL_B as vec2<u32> (hi, lo) pairs, because WGSL
// has no u64.
//
// Colours are byte values from 0 to 255, rounded after each lerp as
// Rgb::lerp rounds on the CPU. Depth is reversed-Z: a cloud pixel
// writes near / view depth and a sky pixel writes 0 (architecture
// section 8).
//
// The pictures of a resource pack (R570) lie in the sky sheet, which
// sky_art.rs lays out and the CPU sky reads too. The sun and the moon
// are squares in the sky that cover it by their brightest channel and
// add their light, as SkyBodies::over does, and the End sky is its
// picture on a box around the eye. A place row is (column, row, width,
// height) in texels, and a width of 0 means that no picture is shown,
// which leaves the built-in art.

struct SkyUniform {
  eye_near: vec4<f32>,
  forward: vec4<f32>,
  right: vec4<f32>,
  up: vec4<f32>,
  view: vec4<f32>,
  sun: vec4<f32>,
  moon: vec4<f32>,
  moon_shape: vec4<f32>,
  zenith: vec4<f32>,
  horizon: vec4<f32>,
  cloud_bright: vec4<f32>,
  cloud_side: vec4<f32>,
  sun_disc: vec4<f32>,
  moon_disc: vec4<f32>,
  glow: vec4<f32>,
  cloud: vec4<f32>,
  params: vec4<f32>,
  flags: vec4<f32>,
  sun_art: vec4<f32>,
  moon_art: vec4<f32>,
  end_art: vec4<f32>,
  art_right: vec4<f32>,
  art_up: vec4<f32>,
  art_params: vec4<f32>,
}

@group(0) @binding(0) var<uniform> sky: SkyUniform;
@group(0) @binding(1) var sky_sheet: texture_2d<f32>;

struct SkyOut {
  @location(0) colour: vec4<f32>,
  @builtin(frag_depth) depth: f32,
}

// The full-screen triangle: three vertices cover the whole target.
@vertex
fn vs_sky(
  @builtin(vertex_index) index: u32,
) -> @builtin(position) vec4<f32> {
  let x = f32(i32(index & 1u) * 4 - 1);
  let y = f32(i32(index >> 1u) * 4 - 1);
  return vec4<f32>(x, y, 0.0, 1.0);
}

// The lerp of byte colours, rounded as Rgb::lerp rounds.
fn lerp_rgb(a: vec3<f32>, b: vec3<f32>, t: f32) -> vec3<f32> {
  let x = a + (b - a) * t;
  return floor(x + vec3<f32>(0.5));
}

// The view ray of a pixel centre, built as pixel_ray builds it.
fn view_ray(frag: vec2<f32>) -> vec3<f32> {
  let nx = frag.x / sky.view.z * 2.0 - 1.0;
  let ny = 1.0 - frag.y / sky.view.w * 2.0;
  let ray = sky.forward.xyz
    + sky.right.xyz * (nx * sky.view.x)
    + sky.up.xyz * (ny * sky.view.y);
  return normalize(ray);
}

// The share of the horizon glow for one direction (glow_weight).
fn glow_weight(dir: vec3<f32>, sun_dir: vec3<f32>, alpha: f32) -> f32 {
  let band = clamp(1.0 - abs(dir.y) / sky.params.z, 0.0, 1.0);
  let dir_len = length(dir.xz);
  let sun_len = length(sun_dir.xz);
  var side = 0.5;
  if (dir_len >= 1e-9 && sun_len >= 1e-9) {
    side = clamp(dot(dir.xz, sun_dir.xz) / (dir_len * sun_len), 0.0, 1.0);
  }
  return clamp(alpha * band * (0.3 + 0.7 * side), 0.0, 1.0);
}

// The 32 by 32 bit product as (hi, lo), built from 16-bit limbs.
fn mul_full(a: u32, b: u32) -> vec2<u32> {
  let a0 = a & 0xffffu;
  let a1 = a >> 16u;
  let b0 = b & 0xffffu;
  let b1 = b >> 16u;
  let p00 = a0 * b0;
  let p01 = a0 * b1;
  let p10 = a1 * b0;
  let p11 = a1 * b1;
  let mid = (p00 >> 16u) + (p01 & 0xffffu) + (p10 & 0xffffu);
  let lo = (p00 & 0xffffu) | (mid << 16u);
  let hi = p11 + (p01 >> 16u) + (p10 >> 16u) + (mid >> 16u);
  return vec2<u32>(hi, lo);
}

// The 64-bit product modulo 2^64.
fn mul64(a: vec2<u32>, b: vec2<u32>) -> vec2<u32> {
  let full = mul_full(a.y, b.y);
  let hi = full.x + a.y * b.x + a.x * b.y;
  return vec2<u32>(hi, full.y);
}

// The 64-bit right shift by s, for s from 1 to 31.
fn shr64(a: vec2<u32>, s: u32) -> vec2<u32> {
  return vec2<u32>(a.x >> s, (a.y >> s) | (a.x << (32u - s)));
}

// haiku_core mix64 (rng.rs, architecture section 4.9): shifts 30, 27,
// and 31, with the two multipliers of the header.
fn mix64(x: vec2<u32>) -> vec2<u32> {
  var z = x ^ shr64(x, 30u);
  z = mul64(z, MIX_MUL_A);
  z = z ^ shr64(z, 27u);
  z = mul64(z, MIX_MUL_B);
  return z ^ shr64(z, 31u);
}

// A signed 32-bit index as its 64-bit two's complement pair.
fn sign_extend(v: i32) -> vec2<u32> {
  let hi = select(0u, 0xffffffffu, v < 0);
  return vec2<u32>(hi, bitcast<u32>(v));
}

// Whether the cloud cell under the point holds cloud, as
// cloud_cell_present does. The fraction keeps the top 24 bits of the
// CPU's 53-bit fraction, which decides a cover of 0.5 exactly.
fn cell_present(at: vec3<f32>) -> bool {
  let ix = i32(floor(at.x / sky.cloud.z));
  let iz = i32(floor(at.z / sky.cloud.z));
  let key = mul64(sign_extend(ix), KEY_X)
    ^ mul64(sign_extend(iz), KEY_Z);
  let m = mix64(key);
  let fraction = f32(m.x >> 8u) / 16777216.0;
  return fraction < sky.cloud.w;
}

// The first cloud a view ray meets, as (distance, bottom face, found),
// the same as cloud_hit in sky_renderer.rs. The loop mirrors its
// CLOUD_SAMPLES steps.
fn cloud_hit(eye: vec3<f32>, dir: vec3<f32>) -> vec3<f32> {
  let miss = vec3<f32>(0.0, 0.0, 0.0);
  if (dir.y <= 0.0) {
    return miss;
  }
  let bottom = sky.cloud.x;
  let fancy = sky.flags.x > 0.5;
  var top = bottom;
  if (fancy) {
    top = bottom + sky.cloud.y;
  }
  if (eye.y >= top) {
    return miss;
  }
  let t_bottom = max((bottom - eye.y) / dir.y, 0.0);
  if (!fancy) {
    if (cell_present(eye + dir * t_bottom)) {
      return vec3<f32>(t_bottom, 1.0, 1.0);
    }
    return miss;
  }
  let t_top = (top - eye.y) / dir.y;
  let samples = u32(sky.params.y);
  for (var s = 0u; s <= samples; s = s + 1u) {
    let frac = f32(s) / f32(samples);
    let t = t_bottom + (t_top - t_bottom) * frac;
    if (cell_present(eye + dir * t)) {
      // The bottom face is the first step when the eye is below it.
      var lit = 0.0;
      if (s == 0u && eye.y <= bottom) {
        lit = 1.0;
      }
      return vec3<f32>(t, lit, 1.0);
    }
  }
  return miss;
}

// The pixel position of a disc centred on the unit direction c, as
// draw_disc computes it. The z lane is 1 when the disc is in front of
// the camera and 0 when it is not.
fn disc_uv(c: vec3<f32>, reach: f32, frag: vec2<f32>) -> vec3<f32> {
  let z = dot(c, sky.forward.xyz);
  if (z < sky.eye_near.w) {
    return vec3<f32>(0.0, 0.0, 0.0);
  }
  let w = sky.view.z;
  let h = sky.view.w;
  let x = dot(c, sky.right.xyz) / (z * sky.view.x);
  let y = dot(c, sky.up.xyz) / (z * sky.view.y);
  let cx = (1.0 + x) * 0.5 * w;
  let cy = (1.0 - y) * 0.5 * h;
  let rx = reach / sky.view.x * w * 0.5;
  let ry = reach / sky.view.y * h * 0.5;
  let u = (frag.x - cx) / rx;
  let v = (cy - frag.y) / ry;
  return vec3<f32>(u, v, 1.0);
}

// Whether a disc position lies inside the disc.
fn in_disc(uv: vec3<f32>) -> bool {
  return uv.z > 0.5 && uv.x * uv.x + uv.y * uv.y <= 1.0;
}

// Whether a moon disc position lies in the lit part (moon_lit).
fn moon_lit(uv: vec3<f32>) -> bool {
  let illum = sky.moon_shape.x;
  let side = sky.moon_shape.y;
  let edge = sqrt(max(1.0 - uv.y * uv.y, 0.0));
  let limit = (1.0 - 2.0 * illum) * edge;
  return side * uv.x >= limit;
}

// The texel at column col and row row of the picture at place in the
// sky sheet, as bytes from 0 to 255 (SkyArt::texel).
fn art_texel(place: vec4<f32>, col: f32, row: f32) -> vec3<f32> {
  let at = vec2<i32>(i32(place.x + col), i32(place.y + row));
  let texel = textureLoad(sky_sheet, at, 0);
  return floor(texel.rgb * 255.0 + vec3<f32>(0.5));
}

// The light of the picture at place along the view direction dir, for
// a body in the unit direction centre whose picture has its top edge
// along up and reaches reach from its centre: nothing off the square
// and nothing behind the viewer (picture_light in sky_bodies.rs).
fn picture_light(
  place: vec4<f32>,
  dir: vec3<f32>,
  centre: vec3<f32>,
  up: vec3<f32>,
  reach: f32,
) -> vec3<f32> {
  let dark = vec3<f32>(0.0);
  let along = dot(dir, centre);
  if (along <= 0.0) {
    return dark;
  }
  let u = dot(dir, sky.art_right.xyz) / (along * reach);
  let v = dot(dir, up) / (along * reach);
  if (abs(u) > 1.0 || abs(v) > 1.0) {
    return dark;
  }
  let col = min(floor((u + 1.0) * 0.5 * place.z), place.z - 1.0);
  let row = min(floor((1.0 - v) * 0.5 * place.w), place.w - 1.0);
  return art_texel(place, col, row);
}

// The light the pictures of the sun and the moon give the sky along a
// view direction (SkyBodies::light): nothing when none is shown, and
// nothing below the horizon.
fn bodies_light(dir: vec3<f32>) -> vec3<f32> {
  var light = vec3<f32>(0.0);
  if (dir.y <= 0.0) {
    return light;
  }
  if (sky.sun_art.z > 0.5) {
    let own = picture_light(
      sky.sun_art,
      dir,
      sky.sun.xyz,
      sky.art_up.xyz,
      sky.art_params.x
    );
    light = min(light + own, vec3<f32>(255.0));
  }
  if (sky.moon_art.z > 0.5) {
    let own = picture_light(
      sky.moon_art,
      dir,
      sky.moon.xyz,
      -sky.art_up.xyz,
      sky.art_params.y
    );
    light = min(light + own, vec3<f32>(255.0));
  }
  return light;
}

// The colour of the End sky along a view direction, from its picture
// on the six faces of a box around the eye (SkyArt::end_colour): the
// picture lies art_params.z times along each side of a face and is
// shown at the strength art_params.w.
fn end_colour(dir: vec3<f32>) -> vec3<f32> {
  let a = abs(dir);
  var s = dir.x;
  var t = dir.y;
  var major = a.z;
  if (a.x >= a.y && a.x >= a.z) {
    s = dir.z;
    t = dir.y;
    major = a.x;
  } else if (a.y >= a.z) {
    s = dir.x;
    t = dir.z;
    major = a.y;
  }
  let place = sky.end_art;
  let turns_s = (s / major + 1.0) * 0.5 * sky.art_params.z;
  let turns_t = (t / major + 1.0) * 0.5 * sky.art_params.z;
  let part_s = turns_s - floor(turns_s);
  let part_t = turns_t - floor(turns_t);
  let col = min(floor(part_s * place.z), place.z - 1.0);
  let row = min(floor(part_t * place.w), place.w - 1.0);
  let texel = art_texel(place, col, row);
  let shown = floor(texel * sky.art_params.w + vec3<f32>(0.5));
  return min(shown, vec3<f32>(255.0));
}

@fragment
fn fs_sky(@builtin(position) frag: vec4<f32>) -> SkyOut {
  let dir = view_ray(frag.xy);
  if (sky.end_art.z > 0.5) {
    // The End sky of a pack is its picture in every direction, with no
    // gradient, cloud, or body (SkyRenderer::draw_end).
    return SkyOut(vec4<f32>(end_colour(dir) / 255.0, 1.0), 0.0);
  }
  let t = sqrt(max(dir.y, 0.0));
  var colour = lerp_rgb(sky.horizon.xyz, sky.zenith.xyz, t);
  if (sky.glow.w > 0.0) {
    let weight = glow_weight(dir, sky.sun.xyz, sky.glow.w);
    colour = lerp_rgb(colour, sky.glow.xyz, weight);
  }
  let hit = cloud_hit(sky.eye_near.xyz, dir);
  if (hit.z > 0.5) {
    var shade = sky.cloud_side.xyz;
    if (hit.y > 0.5) {
      shade = sky.cloud_bright.xyz;
    }
    colour = lerp_rgb(colour, shade, sky.params.x);
    let view_depth = hit.x * dot(dir, sky.forward.xyz);
    let depth = sky.eye_near.w / max(view_depth, sky.eye_near.w);
    return SkyOut(vec4<f32>(colour / 255.0, 1.0), depth);
  }
  if (sky.sun.w > 0.5) {
    let uv = disc_uv(sky.sun.xyz, sky.sun_disc.w, frag.xy);
    if (in_disc(uv)) {
      return SkyOut(vec4<f32>(sky.sun_disc.xyz / 255.0, 1.0), 0.0);
    }
  }
  if (sky.moon.w > 0.5) {
    let uv = disc_uv(sky.moon.xyz, sky.moon_disc.w, frag.xy);
    if (in_disc(uv) && moon_lit(uv)) {
      return SkyOut(vec4<f32>(sky.moon_disc.xyz / 255.0, 1.0), 0.0);
    }
  }
  // The pictures of the sun and the moon over the open sky
  // (SkyBodies::over). Without one this leaves the colour as it is.
  let light = bodies_light(dir);
  let cover = max(light.x, max(light.y, light.z)) / 255.0;
  let under = floor(colour * (1.0 - cover) + vec3<f32>(0.5));
  colour = min(under + light, vec3<f32>(255.0));
  return SkyOut(vec4<f32>(colour / 255.0, 1.0), 0.0);
}

// A star: one point at the pixel that project would pick, or a point
// moved off screen when the star is behind the camera or off the frame.
@vertex
fn vs_star(@location(0) dir: vec4<f32>) -> @builtin(position) vec4<f32> {
  let hidden = vec4<f32>(2.0, 2.0, 0.0, 1.0);
  let z = dot(dir.xyz, sky.forward.xyz);
  if (z < sky.eye_near.w) {
    return hidden;
  }
  let w = sky.view.z;
  let h = sky.view.w;
  let x = dot(dir.xyz, sky.right.xyz) / (z * sky.view.x);
  let y = dot(dir.xyz, sky.up.xyz) / (z * sky.view.y);
  let ix = floor((1.0 + x) * 0.5 * w);
  let iy = floor((1.0 - y) * 0.5 * h);
  if (ix < 0.0 || iy < 0.0 || ix >= w || iy >= h) {
    return hidden;
  }
  let nx = (ix + 0.5) / w * 2.0 - 1.0;
  let ny = 1.0 - (iy + 0.5) / h * 2.0;
  return vec4<f32>(nx, ny, 0.0, 1.0);
}

// A star is white at the star level. The sun and a lit moon are drawn
// over stars on the CPU, so their pixels drop the star here. Under a
// picture of the sun or the moon the star fades by the brightest
// channel of the picture's light (SkyBodies::glare).
@fragment
fn fs_star(@builtin(position) frag: vec4<f32>) -> @location(0) vec4<f32> {
  if (sky.sun.w > 0.5) {
    let uv = disc_uv(sky.sun.xyz, sky.sun_disc.w, frag.xy);
    if (in_disc(uv)) {
      discard;
    }
  }
  if (sky.moon.w > 0.5) {
    let uv = disc_uv(sky.moon.xyz, sky.moon_disc.w, frag.xy);
    if (in_disc(uv) && moon_lit(uv)) {
      discard;
    }
  }
  let light = bodies_light(view_ray(frag.xy));
  let glare = max(light.x, max(light.y, light.z)) / 255.0;
  return vec4<f32>(1.0, 1.0, 1.0, sky.params.w * (1.0 - glare));
}
