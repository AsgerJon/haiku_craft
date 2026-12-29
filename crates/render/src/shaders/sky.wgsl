// The GPU sky: gradient, horizon glow, sun, moon, and stars. The clouds
// come after the land (clouds.wgsl, R587).
//
// This mirrors SkyRenderer::draw in sky_renderer.rs (Spec 1.8.1 and
// 13.1.5).
//
// Colours are byte values from 0 to 255, rounded after each lerp as
// Rgb::lerp rounds on the CPU. The sky writes no depth, so that all that
// is drawn later covers it.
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
  sun_disc: vec4<f32>,
  moon_disc: vec4<f32>,
  glow: vec4<f32>,
  params: vec4<f32>,
  sun_art: vec4<f32>,
  moon_art: vec4<f32>,
  end_art: vec4<f32>,
  art_right: vec4<f32>,
  art_up: vec4<f32>,
  art_params: vec4<f32>,
  end_tint: vec4<f32>,
}

@group(0) @binding(0) var<uniform> sky: SkyUniform;
@group(0) @binding(1) var sky_sheet: texture_2d<f32>;
// The evening. sky_constants.rs writes the figures of the look before this
// text, and twilight.wgsl stands before it too. While the sky is plain
// nothing asks for them (R710, R712).
@group(0) @binding(2) var<uniform> twilight: Twilight;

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

// How deep the middle of a body is under the horizon when what is seen of
// it down there begins to fade, and when it is gone, as sines (SINKS and
// GONE in sky_bodies.rs, R707).
const SINKS: f32 = 0.1564;
const GONE: f32 = 0.225;

// How much is seen under the horizon of a body whose middle has the height
// height (still_seen in sky_bodies.rs).
fn still_seen(height: f32) -> f32 {
  return clamp((height + GONE) / (GONE - SINKS), 0.0, 1.0);
}

// The light own of a body whose middle has the height height, in a
// direction under the horizon or over it (sunk in sky_bodies.rs).
fn sunk(own: vec3<f32>, height: f32, under: bool) -> vec3<f32> {
  if (!under) {
    return own;
  }
  return floor(own * still_seen(height) + vec3<f32>(0.5));
}

// The same for the sun of an evening: a hot body in a warm rim, of which as
// much goes over the horizon as under it, or a square of faint glow would
// stand in the last red (SkyBodies::setting, R712).
fn setting(own: vec3<f32>, under: bool) -> vec3<f32> {
  let seen = still_seen(sky.sun.y);
  var share = seen;
  if (!under) {
    share = mix(1.0, seen, twilight.zenith.w);
  }
  let warm = floor(low_sun(own / 255.0) * 255.0 + vec3<f32>(0.5));
  return floor(warm * share + vec3<f32>(0.5));
}

// The light the pictures of the sun and the moon give the sky along a
// view direction (SkyBodies::light): nothing when none is shown, and
// nothing below art_right.w, where the land ends (R707).
fn bodies_light(dir: vec3<f32>) -> vec3<f32> {
  var light = vec3<f32>(0.0);
  if (dir.y <= sky.art_right.w) {
    return light;
  }
  let under = dir.y <= 0.0;
  if (sky.sun_art.z > 0.5) {
    let own = picture_light(
      sky.sun_art,
      dir,
      sky.sun.xyz,
      sky.art_up.xyz,
      sky.art_params.x
    );
    var left = vec3<f32>(0.0);
    if (twilight.zenith.w > 0.0) {
      left = setting(own, under);
    } else {
      left = sunk(own, sky.sun.y, under);
    }
    light = min(light + left, vec3<f32>(255.0));
  }
  if (sky.moon_art.z > 0.5) {
    let own = picture_light(
      sky.moon_art,
      dir,
      sky.moon.xyz,
      -sky.art_up.xyz,
      sky.art_params.y
    );
    light = min(light + sunk(own, sky.moon.y, under), vec3<f32>(255.0));
  }
  return light;
}

// The colour of the End sky along a view direction, from its picture
// on the six faces of a box around the eye (SkyArt::end_colour): the
// picture lies art_params.z times along each side of a face and is
// shown at the strength art_params.w in the tint end_tint, which the mood
// of the End gives (R646).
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
  let factor = sky.art_params.w * sky.end_tint.xyz;
  let shown = floor(texel * factor + vec3<f32>(0.5));
  return min(shown, vec3<f32>(255.0));
}

// The evening over the sky own of the day, along a view direction. A pattern
// of 4 by 4 pixels hides the steps of bytes in the dark hours (evening_over
// in sky_renderer.rs, R712).
fn evening_over(
  own: vec3<f32>,
  dir: vec3<f32>,
  pixel: vec2<f32>,
) -> vec3<f32> {
  let shown = mix(own, twilight_sky(dir) * 255.0, twilight.zenith.w);
  var steps = array<f32, 16>(
    0.0, 8.0, 2.0, 10.0, 12.0, 4.0, 14.0, 6.0,
    3.0, 11.0, 1.0, 9.0, 15.0, 7.0, 13.0, 5.0
  );
  let at = vec2<u32>(pixel) & vec2<u32>(3u);
  let more = (steps[at.y * 4u + at.x] + 0.5) / 16.0;
  return min(floor(shown + vec3<f32>(more)), vec3<f32>(255.0));
}

// What the clouds leave of a body in the colour body before the open sky, as
// far as they have shut it (SkyBodies::veiled, R712).
fn veiled(body: vec3<f32>, open: vec3<f32>) -> vec3<f32> {
  if (twilight.sun.w <= 0.0) {
    return body;
  }
  return lerp_rgb(body, open, twilight.sun.w);
}

@fragment
fn fs_sky(@builtin(position) frag: vec4<f32>) -> @location(0) vec4<f32> {
  let dir = view_ray(frag.xy);
  if (sky.end_art.z > 0.5) {
    // The End sky of a pack is its picture in every direction, with no
    // gradient or body (SkyRenderer::draw_end).
    return vec4<f32>(end_colour(dir) / 255.0, 1.0);
  }
  let t = sqrt(max(dir.y, 0.0));
  var colour = lerp_rgb(sky.horizon.xyz, sky.zenith.xyz, t);
  if (sky.glow.w > 0.0) {
    let weight = glow_weight(dir, sky.sun.xyz, sky.glow.w);
    colour = lerp_rgb(colour, sky.glow.xyz, weight);
  }
  if (twilight.zenith.w > 0.0) {
    colour = evening_over(colour, dir, frag.xy);
  }
  if (sky.sun.w > 0.5) {
    let uv = disc_uv(sky.sun.xyz, sky.sun_disc.w, frag.xy);
    if (in_disc(uv)) {
      let disc = veiled(sky.sun_disc.xyz, colour);
      return vec4<f32>(disc / 255.0, 1.0);
    }
  }
  if (sky.moon.w > 0.5) {
    let uv = disc_uv(sky.moon.xyz, sky.moon_disc.w, frag.xy);
    if (in_disc(uv) && moon_lit(uv)) {
      let disc = veiled(sky.moon_disc.xyz, colour);
      return vec4<f32>(disc / 255.0, 1.0);
    }
  }
  // The pictures of the sun and the moon over the open sky
  // (SkyBodies::over). Without one this leaves the colour as it is.
  let light = bodies_light(dir);
  let cover = max(light.x, max(light.y, light.z)) / 255.0;
  let under = floor(colour * (1.0 - cover) + vec3<f32>(0.5));
  let shown = min(under + light, vec3<f32>(255.0));
  return vec4<f32>(veiled(shown, colour) / 255.0, 1.0);
}

// A star: a square of params.x by params.x pixels about the place that
// project would give it, one point for each instance (R706), or a point
// moved off screen when the star is behind the camera or the pixel off the
// frame. With a side of 1 it is the pixel that project would pick.
@vertex
fn vs_star(
  @location(0) dir: vec4<f32>,
  @builtin(instance_index) part: u32,
) -> @builtin(position) vec4<f32> {
  let hidden = vec4<f32>(2.0, 2.0, 0.0, 1.0);
  let z = dot(dir.xyz, sky.forward.xyz);
  if (z < sky.eye_near.w) {
    return hidden;
  }
  let w = sky.view.z;
  let h = sky.view.w;
  let x = dot(dir.xyz, sky.right.xyz) / (z * sky.view.x);
  let y = dot(dir.xyz, sky.up.xyz) / (z * sky.view.y);
  let side = u32(sky.params.x);
  let back = (sky.params.x - 1.0) * 0.5;
  let ix = floor((1.0 + x) * 0.5 * w - back) + f32(part % side);
  let iy = floor((1.0 - y) * 0.5 * h - back) + f32(part / side);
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
// channel of the picture's light (SkyBodies::glare). In an evening few are
// left beside the sunset, and in rain none low over the horizon (R712).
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
  let dir = view_ray(frag.xy);
  let light = bodies_light(dir);
  let glare = max(light.x, max(light.y, light.z)) / 255.0;
  var shown = sky.params.w * (1.0 - glare);
  if (twilight.zenith.w > 0.0 || twilight.sun_tint.w > 0.0) {
    shown = shown * star_left(dir);
  }
  return vec4<f32>(1.0, 1.0, 1.0, shown);
}
