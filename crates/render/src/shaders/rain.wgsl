// The falling rain far away and the rainbow in it: one triangle over the
// frame, only while it rains or a last thin rain hangs in the air. It reads
// the uniform and the tables of the clouds and the copy of the depth, and
// writes no depth. In front of it stand twilight.wgsl and shower.wgsl.

// What a ray meets of the rain.
struct Met {
  // The optical depth of the rain that is drawn.
  veil: f32,
  // The same with the last thin rain, which only holds a bow.
  thick: f32,
  // How far away it is in the mean.
  distance: f32,
  // The share of what one sees of it that the sun reaches.
  sunlit: f32,
  // The share that is water and not snow.
  liquid: f32,
  // The light of the lightning on it.
  flashed: f32,
}

// The place on the map in cells out of which the rain falls that is at
// `from` from the eye, whose height is `height` under y 192.
fn rain_cell(from_eye: vec2<f32>, height: f32) -> vec2<i32> {
  let drift = shower.wind.xy * (LEAN * min(height, 0.0));
  let place = cloud.eye.xy + (from_eye + drift) / CELL_BLOCKS;
  return vec2<i32>(floor(place));
}

// How hard it rains where a ray is `ring` blocks away over the ground: what
// is drawn, and that with the last thin rain. One read.
fn rain_on_ring(dir: vec3<f32>, ground: f32, ring: f32) -> vec2<f32> {
  let way = ring / ground;
  let low = RAIN_DEEP - CLOUD_BASE;
  let height = clamp(cloud.eye.z + dir.y * way, low, 0.0);
  let bytes = cloud_bytes(rain_cell(dir.xz * way, height), 1);
  let fall = shower.levels.y * core_of(depth_of(bytes.y));
  var thin = fall;
  if (shower.levels.z > 0.0) {
    let last = smoothstep(
      FALL_FROM, TRACE_FULL, bytes.y - (1.0 - TRACE_COVER)
    );
    thin = max(fall, shower.levels.z * last);
  }
  let strength = STRENGTH_FLOOR + (1.0 - STRENGTH_FLOOR) * bytes.x;
  let more = mix(SHAFT_THIN, SHAFT_THICK,
    smoothstep(SHAFT_START, SHAFT_END, strength));
  // From over the clouds a veil past the last land dissolves downward.
  let gone = smoothstep(FOOT_START, FOOT_END, ring / shower.wind.z)
    * shower.view.z;
  let foot = smoothstep(FOOT_LOW, FOOT_HIGH, height + CLOUD_BASE);
  let seen = more * mix(1.0, foot, gone) * far_share(ring);
  return vec2<f32>(fall, thin) * seen;
}

// The share of the sun that a place under the clouds gets. One read, and
// none for a sun that shines in under all of them.
fn sun_on(place: vec3<f32>) -> f32 {
  let low = shower.sun.w;
  let aside = 1.0 - smoothstep(SUN_UNDER_LOW, SUN_UNDER_HIGH, shower.sun.y);
  if (low <= 0.0 || aside >= 1.0) {
    return low;
  }
  let way = -min(place.y, 0.0) / max(shower.sun.y, SUN_UNDER_LOW);
  let at = cloud.eye.xy + (place.xz + shower.sun.xz * way) / CELL_BLOCKS;
  let ready = cloud_bytes(vec2<i32>(floor(at)), 1).y;
  return low * mix(1.0 - swell_of(depth_of(ready)), 1.0, aside);
}

// The distance over the ground of the ring `number`.
fn ring_at(number: f32) -> f32 {
  return FAR_END * pow(number / RAIN_STEPS, RAIN_POWER);
}

// The rain along a ray up to `end`. The rings are the same for every slope,
// so a curtain hangs straight and no line runs across it.
fn rain_met(dir: vec3<f32>, ground: f32, end: f32) -> Met {
  var met = Met(0.0, 0.0, 0.0, 0.0, 1.0, 0.0);
  let flat = max(ground, 0.000001);
  let last = min(end, FAR_END / flat);
  // Water writes no depth, so rain ends at the level of the sea. A ray that
  // is still over it where the land ends goes on down.
  var low = RAIN_FLOOR - CLOUD_BASE;
  if (cloud.eye.z + dir.y / flat * shower.wind.z >= low) {
    low = RAIN_DEEP - CLOUD_BASE;
  }
  let span = layer_span(dir.y, low, 0.0, last);
  if (span.x >= span.y) {
    return met;
  }
  let away = pow(span.x * flat / FAR_END, 1.0 / RAIN_POWER);
  var number = min(floor(RAIN_STEPS * away), RAIN_STEPS - 1.0);
  var ring = ring_at(number);
  var here = rain_on_ring(dir, flat, ring);
  let back = SUN_THROUGH * max(-dot(dir, shower.sun.xyz), 0.0);
  let near = mix(NEAR_RAIN, 1.0, shower.levels.x);
  var sun = 1.0;
  var front = 0.0;
  var water = 0.0;
  for (var i = 0u; i < RAIN_RINGS; i = i + 1u) {
    if (number >= RAIN_STEPS || ring / flat >= span.y) {
      break;
    }
    let beyond = ring_at(number + 1.0);
    let after = rain_on_ring(dir, flat, beyond);
    let into = max(ring / flat, span.x);
    let until = min(beyond / flat, span.y);
    let way = 0.5 * (into + until);
    let share = (way * flat - ring) / (beyond - ring);
    let place = vec3<f32>(0.0, cloud.eye.z, 0.0) + dir * way;
    let high = place.y + CLOUD_BASE;
    let climate = climate_at(place.xz);
    let dry = mix(1.0, 0.7 * smoothstep(DRY_LOW, DRY_HIGH, high), climate.x);
    let shown = cloud.eye.w + (1.0 - cloud.eye.w)
      * smoothstep(RAIN_SHELTER_START, RAIN_SHELTER_END, way);
    let close = near + (1.0 - near) * smoothstep(NEAR_START, NEAR_END, way);
    let part = mix(here, after, share)
      * (shower.wind.w * dry * max(until - into, 0.0) * shown * close);
    if (number - 2.0 * floor(0.5 * number) < 0.5) {
      sun = sun_on(place);
    }
    let veiled = met.thick + 0.5 * part.y;
    let seen = part.y * exp(-veiled);
    front = front + seen;
    met.sunlit = met.sunlit + seen * sun * exp(-back * veiled);
    if (shower.flash_a.w > 0.0) {
      let level = vec3<f32>(place.x, shower.flash_a.z, place.z);
      met.flashed = met.flashed
        + seen * flash_at(level, FLASH_RAIN_BLOCKS, 0.0);
    }
    met.veil = met.veil + part.x;
    met.thick = met.thick + part.y;
    met.distance = met.distance + part.y * way;
    let snow = smoothstep(-10.0, 10.0, high - climate.y);
    water = water + part.y * (1.0 - snow);
    here = after;
    ring = beyond;
    number = number + 1.0;
  }
  if (met.thick > 0.000001) {
    met.distance = met.distance / met.thick;
    met.sunlit = met.sunlit / front;
    met.flashed = met.flashed / front;
    met.liquid = water / met.thick;
  }
  return met;
}

// Smooth noise along a line, 0 to 1, that changes in 2.5 seconds.
fn slow_noise(at: f32, salt: i32) -> f32 {
  let beat = shower.view.w / 2.5;
  let first = i32(floor(beat));
  let part = smoothstep(0.0, 1.0, beat - floor(beat));
  let a = line_noise(at, salt * 1000 + first);
  let b = line_noise(at, salt * 1000 + first + 1);
  return mix(a, b, part);
}

fn line_noise(at: f32, salt: i32) -> f32 {
  let cell = i32(floor(at));
  let part = smoothstep(0.0, 1.0, at - floor(at));
  return mix(dice(cell, salt), dice(cell + 1, salt), part);
}

// How much denser than its mean the rain is, in curtains that are bound to
// the compass and lean with the wind.
fn curtains(dir: vec3<f32>, met: Met) -> f32 {
  let across = dir.z * shower.wind.x - dir.x * shower.wind.y;
  let side = sign(across) * min(abs(across) * 2.0, 1.0);
  let angle = atan2(dir.x, dir.z) - side * LEAN * dir.y;
  let total = 0.5 * slow_noise(angle / 0.055, 0)
    + 0.3 * slow_noise(angle / 0.019, 1)
    + 0.2 * slow_noise(angle / 0.007, 2);
  let tower = shower.state.z;
  let start = mix(CURTAIN_NEAR, CURTAIN_NEAR_STORM, tower);
  let full = mix(CURTAIN_FAR, CURTAIN_FAR_STORM, tower);
  let soft = CURTAIN_SHARE * met.liquid
    * smoothstep(start, full, met.distance)
    * (1.0 - smoothstep(CURTAIN_UP_START, CURTAIN_UP_END, dir.y))
    * smoothstep(CURTAIN_DOWN_START, CURTAIN_DOWN_END, dir.y);
  return 1.0 + soft * (total * 2.0 - 1.0);
}

// Rain by day: a darker grey of the horizon, paler where the sun is on it.
fn day_veil(dir: vec3<f32>, behind: vec3<f32>, met: Met) -> vec3<f32> {
  let closed = shower.levels.x;
  let tower = shower.state.z;
  let high =
    smoothstep(-80.0, 0.0, cloud.eye.z + dir.y * met.distance);
  let steep = smoothstep(0.0, 0.7, dir.y) * closed;
  var shade = mix(VEIL_SHOWER, VEIL_CLOSED, closed);
  shade = shade * mix(1.0, VEIL_STORM, tower);
  shade = mix(max(shade, VEIL_NIGHT), shade, shower.horizon.w);
  shade = shade * mix(1.0, VEIL_TOP, high * (1.0 - closed));
  shade = shade * mix(1.0, mix(VEIL_STEEP, VEIL_STEEP_STORM, tower), steep);
  shade = mix(shade, VEIL_SNOW, 1.0 - met.liquid);
  let grey = vec3<f32>(dot(behind, vec3<f32>(0.30, 0.59, 0.11)));
  let own = mix(behind, grey, VEIL_GREY * (1.0 - closed))
    * COOL_VEIL * shade;
  let low = shower.side.w;
  let lit = mix(behind * VEIL_SUN, shower.side.rgb, low);
  let toward = dot(dir, shower.sun.xyz);
  let gain = VEIL_GAIN.x + VEIL_GAIN.y * max(-toward, 0.0)
    + VEIL_GAIN.z * pow(max(toward, 0.0), 8.0) + VEIL_GAIN.w * low;
  return mix(own, lit,
    clamp(gain * met.sunlit, 0.0, 1.0) * (1.0 - closed));
}

// Rain at dusk: violet in the shade, gold and rose in the light.
fn dusk_veil(dir: vec3<f32>, flat: vec3<f32>, met: Met) -> vec3<f32> {
  let behind = twilight_sky(flat);
  let w = sunward(dir);
  let still = still_lit(dir);
  var shade = mix(twilight.shade_far.rgb, twilight.shade_near.rgb, w);
  shade = light_mix(shade, behind, DUSK_BEHIND) * DUSK_SHADE;
  shade = light_mix(shade, behind * 0.9, 1.0 - met.liquid);
  let toward = dot(dir, twilight.sun.xyz);
  let near = max(toward, 0.0);
  var full = mix(twilight.lit_far.rgb, twilight.lit_near.rgb, w);
  full = mix(full, twilight.mist_near.rgb, DUSK_MID * w);
  let halo = DUSK_HALO * pow(near, DUSK_POWER);
  full = light_mix(full, twilight.glow.rgb, halo);
  let gain = DUSK_GAIN.x + DUSK_GAIN.y * w
    + DUSK_GAIN.z * max(-toward, 0.0) + DUSK_GAIN.w * pow(near, 8.0);
  return light_mix(shade, full,
    clamp(gain * met.sunlit * still, 0.0, 1.0));
}

// The colour of the rain along a ray.
fn veil_tone(dir: vec3<f32>, met: Met) -> vec3<f32> {
  let flat = level_way(dir);
  let weight = shower.dusk.w
    * (0.3 + 0.7 * max(flat.x * sign(shower.sun.x), 0.0));
  let behind = mix(shower.horizon.rgb, shower.dusk.rgb, weight);
  var c = day_veil(dir, behind, met);
  let level = twilight.zenith.w;
  var sky = behind;
  if (level > 0.0) {
    c = mix(c, dusk_veil(dir, flat, met), level);
    sky = mix(behind, twilight_sky(flat), level);
  }
  let pale = PALE_SHARE * shower.view.z
    * smoothstep(PALE_START, PALE_END, met.distance);
  c = mix(c, sky, pale);
  return mix(c, FLASH_TONE, FLASH_VEIL * met.flashed);
}

// A direction laid flat onto the horizon.
fn level_way(dir: vec3<f32>) -> vec3<f32> {
  let long = max(length(dir.xz), 0.000001);
  return vec3<f32>(dir.x / long, 0.0, dir.z / long);
}

// The colours of a bow over its width, `u` from violet, 0, to red, 1.
fn bow_band(u: f32) -> vec3<f32> {
  let off = (vec3<f32>(u) - BOW_PLACE) / BOW_REACH;
  let t = max(vec3<f32>(1.0) - off * off, vec3<f32>(0.0));
  let r = (u - 0.10) / 0.20;
  let again = max(1.0 - r * r, 0.0);
  let c = t * t + vec3<f32>(VIOLET_RED * again * again, 0.0, 0.0);
  let most = max(c.x, max(c.y, c.z));
  return mix(c, vec3<f32>(most), WHITEN);
}

// The light of both bows for white sunlight, and in the last lane the share
// of what is behind that they hide. `along` is the cosine of the angle to
// the point opposite the sun.
fn bow_light(along: f32) -> vec4<f32> {
  let first = (FIRST_VIOLET - along) / (FIRST_VIOLET - FIRST_RED);
  let second = (along - SECOND_VIOLET) / (SECOND_RED - SECOND_VIOLET);
  let c = FIRST_SHARE * bow_band(first) + SECOND_SHARE * bow_band(second);
  let inside = smoothstep(FIRST_RED, FIRST_VIOLET, along)
    * (1.0 - smoothstep(INNER_START, INNER_END, along));
  let between = smoothstep(SECOND_RED, SECOND_RED + 0.02, along)
    * (1.0 - smoothstep(FIRST_RED - 0.02, FIRST_RED, along));
  let hide = BOW_COVER * max(c.x, max(c.y, c.z)) + DARK_SHARE * between;
  return vec4<f32>(c + vec3<f32>(INNER_SHARE * inside), hide);
}

// How strong the bow is: sunlit water, a sky that is not shut, and little of
// it before land close by. `end` is the distance of the land.
fn bow_share(met: Met, ground: f32, end: f32) -> f32 {
  let water = (1.0 - exp(-met.thick * met.liquid)) * met.sunlit;
  let open = 1.0 - shower.levels.x;
  let far = smoothstep(BOW_START, BOW_END, end * ground);
  return min(water * open / FULL_RAIN, 1.0) * shower.shine.w
    * mix(BOW_NEAR, 1.0, far);
}

// The rain and the bow before what is `end` blocks away: the colour, with
// its share in it already, and that share.
fn rain_before(dir: vec3<f32>, ground: f32, end: f32) -> vec4<f32> {
  let met = rain_met(dir, ground, end);
  if (met.thick <= 0.0) {
    return vec4<f32>(0.0, 0.0, 0.0, 0.0);
  }
  var share = 0.0;
  var colour = vec3<f32>(0.0);
  if (met.veil > 0.0) {
    share = 1.0 - exp(-met.veil * curtains(dir, met));
    colour = veil_tone(dir, met) * share;
  }
  let along = -dot(dir, shower.sun.xyz);
  if (along > SECOND_VIOLET && shower.shine.w > 0.0) {
    let bow = bow_light(along);
    let strong = bow_share(met, ground, end);
    let left = 1.0 - bow.w * strong;
    colour = colour * left + bow.rgb * shower.shine.rgb * strong;
    share = 1.0 - (1.0 - share) * left;
  }
  return vec4<f32>(colour, share);
}
