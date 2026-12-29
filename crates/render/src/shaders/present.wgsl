// Present: the composite pass, the last pass of a GPU frame (lag stage
// 27). For each pixel of its target it takes a texel of the frame, moves
// it by the screen effects, reads the world there, tints it, lays the HUD
// and the screens over it, and adds the shimmer of the enchanted items in
// them (R590). The world may have more texels than the overlay with the HUD
// and the screens, and each of the two is read by a map of its own (R706).
//
// Every step is whole-number arithmetic on texels read with textureLoad,
// so the picture is the one the CPU path makes with ScreenEffects::apply,
// Overlay::lay_over, Overlay::shimmer_over and Renderer::present, value
// for value.

struct Present {
  // The size of the world's picture, in texels.
  frame: vec2<u32>,
  // The size of the target, in pixels.
  window: vec2<u32>,
  // x: 1 when the nausea wobble is on. y: 1 when the portal ripple is on.
  // z: 1 when a tint changes a channel value. w: 1 when the frame drew a
  // world, 0 when only screens are shown.
  flags: vec4<u32>,
  // The colour under the screens of a frame with no world, as bytes: red,
  // green, blue, and 255.
  background: vec4<u32>,
  // The place of the shimmer's picture (GlintScroll). x: the overlay texels
  // that it covers on each side, 0 when nothing shimmers. y, z: the texels
  // of the picture that it is shifted by, across and down. w: the texels of
  // a side of it.
  glint: vec4<u32>,
  // The size of the overlay, in texels: that of the world, or less (R706).
  gui: vec2<u32>,
};

@group(0) @binding(0) var<uniform> present: Present;
@group(0) @binding(1) var world: texture_2d<f32>;
@group(0) @binding(2) var overlay: texture_2d<f32>;
@group(0) @binding(3) var tint: texture_2d<f32>;
@group(0) @binding(4) var<storage, read> shift: array<i32>;
@group(0) @binding(5) var marks: texture_2d<u32>;
@group(0) @binding(6) var light: texture_2d<f32>;

// One triangle that covers the whole target.
@vertex
fn vs_main(
  @builtin(vertex_index) index: u32,
) -> @builtin(position) vec4<f32> {
  let x = f32(i32(index & 1u) * 4 - 1);
  let y = f32(i32(index >> 1u) * 4 - 1);
  return vec4<f32>(x, y, 0.0, 1.0);
}

// A texel of 0 to 1 as bytes of 0 to 255, rounded to the nearest.
fn bytes(c: vec4<f32>) -> vec4<u32> {
  return vec4<u32>(c * 255.0 + vec4<f32>(0.5));
}

@fragment
fn fs_main(@builtin(position) at: vec4<f32>) -> @location(0) vec4<f32> {
  // The frame texel under this target pixel: the nearest-neighbour map of
  // Renderer::present, `out * frame / window`, rounded down.
  let out_px = vec2<u32>(at.xy);
  let src = out_px * present.frame / present.window;
  // The overlay texel under it, by the same map (R706).
  let cell = out_px * present.gui / present.window;
  let size = vec2<i32>(present.frame);
  // The world texel that the screen effects show there. The CPU applies
  // the wobble and then the ripple, so read backwards the ripple's shift
  // comes first (ScreenEffects::source). The words of `shift` are the
  // ripple's shift of each row, its shift of each column, and the
  // wobble's shift of each row.
  var p = vec2<i32>(src);
  if (present.flags.y != 0u) {
    let sx = clamp(p.x + shift[p.y], 0, size.x - 1);
    let sy = clamp(p.y + shift[size.y + p.x], 0, size.y - 1);
    p = vec2<i32>(sx, sy);
  }
  if (present.flags.x != 0u) {
    p.x = clamp(p.x + shift[size.y + size.x + p.y], 0, size.x - 1);
  }
  var seen = present.background;
  if (present.flags.w != 0u) {
    seen = bytes(textureLoad(world, p, 0));
  }
  // Every tint of the frame is one table: texel v holds what the value v
  // turns into in each channel.
  var tinted = seen.rgb;
  if (present.flags.z != 0u) {
    let red = bytes(textureLoad(tint, vec2<i32>(i32(seen.r), 0), 0)).r;
    let green = bytes(textureLoad(tint, vec2<i32>(i32(seen.g), 0), 0)).g;
    let blue = bytes(textureLoad(tint, vec2<i32>(i32(seen.b), 0), 0)).b;
    tinted = vec3<u32>(red, green, blue);
  }
  // The overlay is premultiplied, and the effects do not move it, so it
  // is read at the texel the map gave. It is laid over the world as
  // Overlay::lay_over lays it.
  let over = bytes(textureLoad(overlay, vec2<i32>(cell), 0));
  let sum = over.rgb * 255u + tinted * (255u - over.a) + vec3<u32>(127u);
  let laid = sum / 255u;
  // The shimmer moves over the marked texels of the overlay, which is not
  // painted anew for it (Overlay::shimmer_over).
  var shown = laid;
  if (present.glint.x != 0u) {
    let mark = textureLoad(marks, vec2<i32>(cell), 0).r;
    let span = vec2<u32>(present.glint.x);
    let side = vec2<u32>(present.glint.w);
    let place = (cell % span * side / span + present.glint.yz) % side;
    let add = bytes(textureLoad(light, vec2<i32>(place), 0)).rgb * mark;
    let sum_lit = laid + (add + vec3<u32>(127u)) / 255u;
    shown = min(sum_lit, vec3<u32>(255u));
  }
  return vec4<f32>(vec3<f32>(shown) / 255.0, 1.0);
}
