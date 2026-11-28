//! Spec checks for haiku_render, using only the public API.
//!
//! Each test names the spec section it checks. Line numbers (L...)
//! refer to cleanroom-game-description.md. Rules that live in private
//! modules, or that need a Scene built from other crates, are not
//! covered here.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_render::RenderSettings;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// Asserts that `actual` equals `expected` within a small tolerance.
fn check_eq(label: &str, actual: f32, expected: f32) {
  assert!(
    (actual - expected).abs() < 1e-6,
    "{}: expected {}, got {}",
    label,
    expected,
    actual
  );
}

/// Asserts that `actual` lies in the closed range `lo` to `hi`.
fn check_range(label: &str, actual: f32, lo: f32, hi: f32) {
  assert!(
    actual >= lo && actual <= hi,
    "{}: expected {} to {}, got {}",
    label,
    lo,
    hi,
    actual
  );
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[test]
fn spec_12_12_fov_default_is_70() {
  // L5917: field of view slider from 30 to 110 degrees, default 70.
  let s = RenderSettings::default();
  check_eq("fov_degrees default", s.fov_degrees, 70.0);
  check_range("fov_degrees slider", s.fov_degrees, 30.0, 110.0);
}

#[test]
fn spec_13_1_1_render_distance_default_is_12() {
  // L5968: render distance selectable from 2 to 32 chunks, default 12.
  let s = RenderSettings::default();
  assert_eq!(s.render_distance, 12, "render_distance default");
  assert!(
    s.render_distance >= 2 && s.render_distance <= 32,
    "render_distance: expected 2 to 32, got {}",
    s.render_distance
  );
}

#[test]
fn spec_13_1_1_chunk_fade_default_is_0_75_seconds() {
  // L5973: chunk fade time from 0 to 2 seconds, default 0.75.
  let s = RenderSettings::default();
  check_eq("chunk_fade_seconds default", s.chunk_fade_seconds, 0.75);
  check_range("chunk_fade_seconds range", s.chunk_fade_seconds, 0.0, 2.0);
}

#[test]
fn spec_13_1_1_fov_effects_default_is_1() {
  // L5975: FOV effects scale from 0 to 1, default 1.
  let s = RenderSettings::default();
  check_eq("fov_effects default", s.fov_effects, 1.0);
  check_range("fov_effects range", s.fov_effects, 0.0, 1.0);
}

#[test]
fn spec_13_1_1_gamma_default_is_half() {
  // L5976: brightness (gamma) from 0 to 1, default 0.5.
  let s = RenderSettings::default();
  check_eq("gamma default", s.gamma, 0.5);
  check_range("gamma range", s.gamma, 0.0, 1.0);
}

#[test]
fn spec_13_1_1_damage_tilt_default_is_1() {
  // L5978: damage tilt from 0 to 1, default 1.
  let s = RenderSettings::default();
  check_eq("damage_tilt default", s.damage_tilt, 1.0);
  check_range("damage_tilt range", s.damage_tilt, 0.0, 1.0);
}
