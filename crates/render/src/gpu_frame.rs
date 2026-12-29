//! GpuFrame: the camera and fog data every GPU world pass reads.
//!
//! Positions reach the shaders relative to the eye, in single precision,
//! so the view matrix is a rotation only. Depth is reversed: a point at
//! view depth `z` lands at `near / z`, so nearer surfaces are larger and
//! the depth buffer clears to 0 (architecture section 8).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{Rgb, Vec3};

use crate::camera::Camera;
use crate::fog::RENDER_RAMP_START;
use crate::overhead::Overhead;
use crate::renderer::{half_tangents, view_basis};
use crate::sky_renderer::HORIZON_BAND;
use crate::sky_tones::SkyTones;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The number of bytes of one `FrameUniform` as the shaders read it.
pub(crate) const FRAME_BYTES: usize = 240;

/// The number of `f32` values in a 4 by 4 matrix.
const MATRIX_LEN: usize = 16;

/// The seconds after which the specks in an End Portal are where they began
/// (own tunable, R662). The slowest layers drift a block in 16 seconds.
const DRIFT_SECONDS: f64 = 256.0;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The per-frame uniform block, in the layout of `struct Frame` in the
/// WGSL shaders: two matrices and seven vectors, all 16-byte aligned.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct FrameUniform {
  /// World-to-view rotation, column-major, applied to eye-relative points.
  pub(crate) view: [[f32; 4]; 4],
  /// Reversed-Z perspective projection, column-major.
  pub(crate) proj: [[f32; 4]; 4],
  /// The fog colour as `r, g, b, 0` in 0 to 1.
  pub(crate) fog_colour: [f32; 4],
  /// The cylinder ramp start and end, then the environment ramp start
  /// and end, all in blocks.
  pub(crate) fog_ramp: [f32; 4],
  /// `x` is 1 when the environment ramp applies, else 0. `y` is 0 when the
  /// fog has one colour. When it takes that of the sky behind each place
  /// (`with_sky`), it is 1 with the sun in the east and -1 with the sun in
  /// the west, and the fog colour is that of the horizon. `z` and `w` are
  /// the place of the shimmer over enchanted things (`with_glint`), which
  /// has no row of its own, so that a frame writes no byte more (R590).
  pub(crate) fog_flags: [f32; 4],
  /// The sky colour that faded chunks blend from, as `r, g, b, 0`.
  pub(crate) fade_colour: [f32; 4],
  /// The colour of the sky straight up, then how high the glow reaches, as
  /// the height of a unit direction. All 0 for a fog of one colour (R617).
  pub(crate) sky_zenith: [f32; 4],
  /// The colour of the glow over the horizon, then how strong it is. All 0
  /// for a fog of one colour (R617).
  pub(crate) sky_glow: [f32; 4],
  /// The eye on the map of the clouds, east and south in cells, its height
  /// over their underside in blocks, and how open the sky is over it, from
  /// 0 to 1: what `cloud.eye` is in the shader of the clouds. All 0 where
  /// there are no clouds (`with_clouds`, R710).
  pub(crate) map_eye: [f32; 4],
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl FrameUniform {
  /// The frame data of `cam` drawn into `width` by `height` pixels.
  ///
  /// `fog` is `Fog::colour` and `Fog::environment` of the frame, and
  /// `fade` is the overworld sky colour that fading chunks blend from.
  /// `render_blocks` is the render distance in blocks, the far end of the
  /// fog ramp (Fog::apply).
  ///
  /// # Panics
  ///
  /// When `render_blocks` is not positive, or the frame is empty.
  pub(crate) fn new(
    cam: &Camera,
    size: (u32, u32),
    fog: (Rgb, Option<(f64, f64)>),
    fade: Rgb,
    render_blocks: f64,
  ) -> FrameUniform {
    let (width, height) = size;
    assert!(
      render_blocks.is_finite() && render_blocks > 0.0,
      "fog needs a positive render distance, got {render_blocks}"
    );
    assert!(width > 0 && height > 0, "a frame needs a non-zero size");
    let (forward, right, up) = view_basis(cam);
    let view = [
      [right.x as f32, up.x as f32, forward.x as f32, 0.0],
      [right.y as f32, up.y as f32, forward.y as f32, 0.0],
      [right.z as f32, up.z as f32, forward.z as f32, 0.0],
      [0.0, 0.0, 0.0, 1.0],
    ];
    let (tan_x, tan_y) = half_tangents(cam, width, height);
    let near = cam.near;
    let proj = [
      [(1.0 / tan_x) as f32, 0.0, 0.0, 0.0],
      [0.0, (1.0 / tan_y) as f32, 0.0, 0.0],
      [0.0, 0.0, 0.0, 1.0],
      [0.0, 0.0, near, 0.0],
    ];
    let (colour, environment) = fog;
    let ramp_start = RENDER_RAMP_START * render_blocks;
    let (env_on, env_start, env_end) = match environment {
      Some((start, end)) => (1.0, start as f32, end as f32),
      None => (0.0, 0.0, 1.0),
    };
    FrameUniform {
      view,
      proj,
      fog_colour: colour_row(colour, 0.0),
      fog_ramp: [
        ramp_start as f32,
        render_blocks as f32,
        env_start,
        env_end,
      ],
      fog_flags: [env_on, 0.0, 0.0, 0.0],
      fade_colour: colour_row(fade, 0.0),
      sky_zenith: [0.0; 4],
      sky_glow: [0.0; 4],
      map_eye: [0.0; 4],
    }
  }

  /// The same frame with a fog that takes the colour of `sky` behind each
  /// place: its tones and the direction of its sun (`Fog::sky`, R617). With
  /// None nothing changes.
  ///
  /// The colour of the fog must be that of the horizon already. The sun goes
  /// from the east over the middle of the sky to the west, so its side is
  /// all that the glow asks for (`sun_direction`).
  ///
  /// # Panics
  ///
  /// When the colour of the fog is another one than that of the horizon.
  pub(crate) fn with_sky(
    mut self,
    sky: Option<(SkyTones, Vec3)>,
  ) -> FrameUniform {
    let Some((tones, sun)) = sky else {
      return self;
    };
    assert!(
      self.fog_colour == colour_row(tones.horizon, 0.0),
      "the fog of a sky begins with the colour of its horizon"
    );
    let (glow, strength) = tones.glow.unwrap_or((tones.horizon, 0.0));
    self.fog_flags[1] = if sun.x > 0.0 { 1.0 } else { -1.0 };
    self.sky_zenith = colour_row(tones.zenith, HORIZON_BAND as f32);
    self.sky_glow = colour_row(glow, strength);
    self
  }

  /// The same frame under the clouds `over`, with a sky over the eye that is
  /// as open as `open` says, from 0 to 1 (`openness`, R710).
  pub(crate) fn with_clouds(
    mut self,
    over: &Overhead<'_>,
    open: f64,
  ) -> FrameUniform {
    let [east, south, height] = over.map_eye();
    self.map_eye = [east, south, height, open].map(|lane| lane as f32);
    self
  }

  /// The same frame with the shimmer over enchanted things where `shift`
  /// puts it (`GlintScroll::in_world`, R590).
  pub(crate) fn with_glint(mut self, shift: [f32; 2]) -> FrameUniform {
    self.fog_flags[2] = shift[0];
    self.fog_flags[3] = shift[1];
    self
  }

  /// The same frame with the specks in an End Portal where they have
  /// drifted to at `seconds`, as the share of `DRIFT_SECONDS` that has gone
  /// by since they were last where they began (R662).
  pub(crate) fn with_drift(mut self, seconds: f64) -> FrameUniform {
    let gone = (seconds / DRIFT_SECONDS).rem_euclid(1.0);
    self.fade_colour[3] = gone as f32;
    self
  }

  /// The uniform as bytes, in the order of the WGSL struct.
  pub(crate) fn to_bytes(self) -> Vec<u8> {
    let mut out = Vec::with_capacity(FRAME_BYTES);
    push_matrix(&mut out, &self.view);
    push_matrix(&mut out, &self.proj);
    let rows = [
      self.fog_colour,
      self.fog_ramp,
      self.fog_flags,
      self.fade_colour,
      self.sky_zenith,
      self.sky_glow,
      self.map_eye,
    ];
    for row in rows {
      push_floats(&mut out, &row);
    }
    out
  }
}

/// `colour` as a row with channels from 0 to 1 and `last` in its last lane.
fn colour_row(colour: Rgb, last: f32) -> [f32; 4] {
  let [red, green, blue] =
    [colour.r, colour.g, colour.b].map(|c| f32::from(c) / 255.0);
  [red, green, blue, last]
}

/// Appends the values of a column-major matrix as little-endian floats.
fn push_matrix(out: &mut Vec<u8>, m: &[[f32; 4]; 4]) {
  let mut flat = [0.0_f32; MATRIX_LEN];
  for (c, column) in m.iter().enumerate() {
    flat[c * 4..c * 4 + 4].copy_from_slice(column);
  }
  push_floats(out, &flat);
}

/// The place of `point` from `eye`, in blocks. It is moved to the eye in
/// double precision before it is narrowed, so far geometry keeps its
/// accuracy.
pub(crate) fn from_eye(point: Vec3, eye: Vec3) -> [f32; 3] {
  let rel = point - eye;
  [rel.x as f32, rel.y as f32, rel.z as f32]
}

/// Appends each value as four little-endian bytes, all of them at once
/// (R648).
pub(crate) fn push_floats<const N: usize>(
  out: &mut Vec<u8>,
  values: &[f32; N],
) {
  out.extend_from_slice(values.map(f32::to_le_bytes).as_flattened());
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::dream_look::{dream_haze, DREAM_HORIZON};

  /// The product of a column-major matrix and a vector.
  fn transform(m: &[[f32; 4]; 4], v: [f32; 4]) -> [f32; 4] {
    let mut out = [0.0_f32; 4];
    for (r, slot) in out.iter_mut().enumerate() {
      *slot = (0..4).map(|c| m[c][r] * v[c]).sum();
    }
    out
  }

  fn camera() -> Camera {
    Camera {
      eye: haiku_core::Vec3::new(0.0, 0.0, 0.0),
      yaw: 0.0,
      pitch: 0.0,
      roll: 0.0,
      fov_y_degrees: 70.0,
      near: 0.05,
      far: 512.0,
    }
  }

  #[test]
  fn r648_the_floats_are_appended_in_their_order() {
    let mut out = vec![7_u8];
    push_floats(&mut out, &[1.5, -2.0]);
    let words = [1.5_f32.to_le_bytes(), (-2.0_f32).to_le_bytes()].concat();
    assert_eq!(out[0], 7, "what was there stays");
    assert_eq!(out[1..], words);
  }

  #[test]
  fn frame_bytes_match_the_wgsl_struct_size() {
    let frame = FrameUniform::new(
      &camera(),
      (64, 36),
      (Rgb::from_hex(0x80_A0_FF), None),
      Rgb::from_hex(0x80_A0_FF),
      192.0,
    );
    assert_eq!(frame.to_bytes().len(), FRAME_BYTES);
  }

  #[test]
  fn r590_the_place_of_the_shimmer_lies_in_the_free_words() {
    let colour = Rgb::from_hex(0x80_A0_FF);
    let fog = (colour, Some((1.0, 2.0)));
    let frame = FrameUniform::new(&camera(), (64, 36), fog, colour, 192.0);
    let lit = frame.with_glint([224.0, 240.5]);
    assert_eq!(lit.fog_flags, [1.0, 0.0, 224.0, 240.5]);
    let (before, after) = (frame.to_bytes(), lit.to_bytes());
    // The two matrices, two rows, and two words of the flags come before.
    assert_eq!(before[..168], after[..168]);
    let floats = [224.0_f32.to_le_bytes(), 240.5_f32.to_le_bytes()];
    assert_eq!(after[168..176], floats.concat());
    assert_eq!(before[176..], after[176..]);
  }

  #[test]
  fn r662_the_drift_of_the_specks_lies_in_a_free_word_and_starts_again() {
    let colour = Rgb::from_hex(0x80_A0_FF);
    let fog = (colour, None);
    let frame = FrameUniform::new(&camera(), (64, 36), fog, colour, 192.0);
    let at = |seconds: f64| frame.with_drift(seconds).fade_colour[3];
    assert_eq!((at(0.0), at(64.0)), (0.0, 0.25));
    assert_eq!(at(64.0 + DRIFT_SECONDS), 0.25);
    let (before, after) =
      (frame.to_bytes(), frame.with_drift(64.0).to_bytes());
    assert_eq!(before[..188], after[..188], "the colour stays");
    assert_eq!(after[188..192], 0.25_f32.to_le_bytes());
    assert_eq!(before[192..], after[192..]);
  }

  #[test]
  fn depth_is_near_over_view_depth() {
    let frame = FrameUniform::new(
      &camera(),
      (64, 36),
      (Rgb::from_hex(0x80_A0_FF), None),
      Rgb::from_hex(0x80_A0_FF),
      192.0,
    );
    let clip = transform(&frame.proj, [0.0, 0.0, 2.0, 1.0]);
    let depth = clip[2] / clip[3];
    assert!((depth - 0.025).abs() < 1e-6, "depth was {depth}");
  }

  #[test]
  fn view_depth_one_at_the_edge_of_the_field_is_tan_limited() {
    let frame = FrameUniform::new(
      &camera(),
      (64, 36),
      (Rgb::from_hex(0x80_A0_FF), None),
      Rgb::from_hex(0x80_A0_FF),
      192.0,
    );
    let (tan_x, _) = half_tangents(&camera(), 64, 36);
    let clip = transform(&frame.proj, [tan_x as f32 * 3.0, 0.0, 3.0, 1.0]);
    let ndc_x = clip[0] / clip[3];
    assert!((ndc_x - 1.0).abs() < 1e-5, "ndc x was {ndc_x}");
  }

  #[test]
  fn r617_the_haze_of_the_dream_brings_the_colours_of_its_sky() {
    let fog = (DREAM_HORIZON, None);
    let plain =
      FrameUniform::new(&camera(), (64, 36), fog, DREAM_HORIZON, 192.0);
    assert_eq!(plain.with_sky(None), plain, "a fog of one colour");
    assert_eq!(plain.to_bytes()[192..], [0_u8; 48]);
    let dream = plain.with_sky(Some(dream_haze()));
    assert_eq!(dream.fog_flags, [0.0, -1.0, 0.0, 0.0], "the sun has set");
    let byte = |channel: u8| f32::from(channel) / 255.0;
    let zenith = [byte(0x5C), byte(0x66), byte(0xAC), 0.25];
    assert_eq!(dream.sky_zenith, zenith);
    let glow = [byte(0xFF), byte(0xCB), byte(0x96), 0.55];
    assert_eq!(dream.sky_glow, glow);
    // Nothing else is another one.
    let (before, after) = (plain.to_bytes(), dream.to_bytes());
    assert_eq!(before[..164], after[..164]);
    assert_eq!(before[168..192], after[168..192]);
    assert_eq!(before[224..], after[224..]);
  }

  #[test]
  fn r710_the_eye_on_the_map_of_the_clouds_is_the_last_row() {
    use crate::cloud_map::CloudMap;
    use crate::cloud_sky::CloudSky;
    use crate::sky_mood::SkyMood;
    let grey = Rgb::from_hex(0x80_80_80);
    let frame =
      FrameUniform::new(&camera(), (64, 36), (grey, None), grey, 192.0);
    let sky = CloudSky::dream(0.0, false);
    let clouds = Some((CloudMap::title(), &sky));
    let eye = Vec3::new(8.0, 100.0, 40.0);
    let over = Overhead::new(clouds, eye, &SkyMood::PLAIN);
    let under = frame.with_clouds(&over, 0.25);
    assert_eq!(under.map_eye, [2.0, 10.0, -92.0, 0.25]);
    let (before, after) = (frame.to_bytes(), under.to_bytes());
    assert_eq!(before[..224], after[..224], "nothing else is another one");
    assert_eq!(after[232..236], (-92.0_f32).to_le_bytes());
  }

  #[test]
  #[should_panic(expected = "the colour of its horizon")]
  fn r617_a_haze_of_another_colour_than_the_horizon_is_refused() {
    let grey = Rgb::from_hex(0x80_80_80);
    let frame =
      FrameUniform::new(&camera(), (64, 36), (grey, None), grey, 192.0);
    frame.with_sky(Some(dream_haze()));
  }

  #[test]
  fn r617_the_three_shaders_read_the_frame_as_it_is_written() {
    let written = [
      "view: mat4x4<f32>,",
      "proj: mat4x4<f32>,",
      "fog_colour: vec4<f32>,",
      "fog_ramp: vec4<f32>,",
      "fog_flags: vec4<f32>,",
      "fade_colour: vec4<f32>,",
      "sky_zenith: vec4<f32>,",
      "sky_glow: vec4<f32>,",
      "map_eye: vec4<f32>,",
    ];
    assert_eq!((2 * 4 + 7) * 16, FRAME_BYTES);
    // The text from `head` to the end of that struct or function.
    let part = |source: &'static str, head: &str| -> &'static str {
      let start = source.find(head).expect("the shader has it");
      let rest = &source[start..];
      &rest[..rest.find("\n}").expect("it ends")]
    };
    let shaders = [
      include_str!("shaders/terrain.wgsl"),
      include_str!("shaders/flat.wgsl"),
      include_str!("shaders/skin.wgsl"),
    ];
    let fields = |source: &'static str| -> Vec<&'static str> {
      part(source, "struct Frame {")
        .lines()
        .skip(1)
        .map(str::trim)
        .filter(|line| !line.starts_with("//"))
        .collect()
    };
    let toward = part(shaders[0], "fn fog_toward(");
    for source in shaders {
      assert_eq!(fields(source), written);
      assert_eq!(part(source, "fn fog_toward("), toward, "one haze");
      assert!(source.contains("mix(colour, fog_toward(rel), amount)"));
    }
    // The drops have no fog of the dream, but the same frame (R710).
    assert_eq!(fields(include_str!("shaders/drops.wgsl")), written);
  }
}
