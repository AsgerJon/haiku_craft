//! Build script of `haiku_craft`: gives the binary the run path of the
//! ALSA library that `haiku_audio` links (architecture R379).
//!
//! `haiku_audio` reports the directory through the `libdir` metadata of
//! its `haiku_alsa` link name. A run path that a dependency sets does
//! not reach this binary, so the binary sets its own.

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
    Err(e) => panic!("haiku_craft: {ALSA_DIR_VAR} is unreadable: {e}"),
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
