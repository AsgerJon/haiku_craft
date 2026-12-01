//! Build script of `haiku_game`: gives its test binaries the run path of
//! the ALSA library that `haiku_audio` links (architecture R380).
//!
//! The session holds the sound handle of `haiku_audio`, so the unit and
//! integration tests of this crate load `libasound` at run time. A run
//! path that a dependency sets does not reach those binaries, so this
//! script sets it, as `haiku_craft` does for its binary (R379).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::env;
use std::env::VarError;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The variable cargo sets from the `libdir` metadata of `haiku_audio`.
const ALSA_DIR_VAR: &str = "DEP_HAIKU_ALSA_LIBDIR";

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// Adds the rpath of the ALSA library. `haiku_audio` reports no
/// directory on targets without ALSA, and then nothing is added.
fn main() {
  println!("cargo:rerun-if-changed=build.rs");
  match env::var(ALSA_DIR_VAR) {
    Ok(dir) => println!("cargo:rustc-link-arg=-Wl,-rpath,{dir}"),
    Err(VarError::NotPresent) => {}
    Err(e) => panic!("haiku_game: {ALSA_DIR_VAR} is unreadable: {e}"),
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
