// What the shaders of the land and of the drops ask of the map of the clouds
// over a place (R710). sky_constants.rs writes the figures before this text,
// and shower.wgsl stands before it too. Each shader declares
//   @group(0) @binding(0) var<uniform> frame: Frame;
//   @group(0) @binding(3) var strengths: texture_2d<u32>;
// with the row map_eye in struct Frame. A place is given from the eye, in
// blocks. overhead.rs has the same for the processor, with the same names.

// How ready the clouds straight over a place are to rain, 0 to 1. One read.
fn ready_over(place: vec3<f32>) -> f32 {
  let at = frame.map_eye.xy + place.xz / CELL_BLOCKS;
  let cell = vec2<i32>(floor(at)) & vec2<i32>(MAP_CELLS - 1);
  return f32(textureLoad(strengths, cell, 0).y) / 255.0;
}

// The same for the clouds out of which the rain at a place has fallen, which
// the wind has carried along on its way down. One read.
fn ready_of_rain(place: vec3<f32>) -> f32 {
  let height = frame.map_eye.z + place.y;
  let drift = shower.wind.xy * (LEAN * min(height, 0.0));
  return ready_over(place + vec3<f32>(drift.x, 0.0, drift.y));
}
