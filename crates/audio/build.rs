//! Build script of `haiku_audio`: records the directory of the ALSA
//! library that the sound device layer links (architecture R379).
//!
//! `alsa-sys` links `libasound` by name and finds it with pkg-config,
//! but a binary finds a shared library at run time only through its
//! loader path. This script asks pkg-config for the library directory,
//! passes it to the linker as an rpath, and reports it to the build
//! scripts of dependents as the `libdir` metadata of `haiku_alsa`.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::env;
use std::process::Command;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Target operating systems whose cpal build links ALSA.
const ALSA_TARGET_OSES: [&str; 4] =
  ["linux", "dragonfly", "freebsd", "netbsd"];

/// The pkg-config package that names the ALSA library.
const ALSA_PACKAGE: &str = "alsa";

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// Asks pkg-config for the library directory of ALSA.
///
/// # Errors
///
/// The reason, as text, when pkg-config cannot run, fails, gives no
/// directory, or gives one with a comma, which a linker argument cannot
/// carry.
fn alsa_libdir() -> Result<String, String> {
  let tool =
    env::var_os("PKG_CONFIG").unwrap_or_else(|| "pkg-config".into());
  let output = Command::new(&tool)
    .args(["--variable=libdir", ALSA_PACKAGE])
    .output()
    .map_err(|e| format!("cannot run {tool:?}: {e}"))?;
  if !output.status.success() {
    let stderr = String::from_utf8_lossy(&output.stderr);
    return Err(format!("pkg-config failed: {}", stderr.trim()));
  }
  let stdout = String::from_utf8(output.stdout)
    .map_err(|e| format!("pkg-config output is not UTF-8: {e}"))?;
  let dir = stdout.trim();
  if dir.is_empty() {
    return Err(format!("pkg-config gave no libdir for {ALSA_PACKAGE}"));
  }
  if dir.contains(',') {
    return Err(format!("the libdir {dir} has a comma"));
  }
  Ok(dir.to_string())
}

/// Reports the ALSA library directory to cargo. Targets without ALSA
/// report nothing.
fn main() {
  println!("cargo:rerun-if-changed=build.rs");
  println!("cargo:rerun-if-env-changed=PKG_CONFIG");
  println!("cargo:rerun-if-env-changed=PKG_CONFIG_PATH");
  println!("cargo:rerun-if-env-changed=PKG_CONFIG_LIBDIR");
  let os = env::var("CARGO_CFG_TARGET_OS")
    .expect("cargo sets CARGO_CFG_TARGET_OS for build scripts");
  if !ALSA_TARGET_OSES.contains(&os.as_str()) {
    return;
  }
  let dir = match alsa_libdir() {
    Ok(dir) => dir,
    Err(reason) => {
      panic!("haiku_audio: no ALSA library directory: {reason}")
    }
  };
  println!("cargo:rustc-link-arg=-Wl,-rpath,{dir}");
  println!("cargo:libdir={dir}");
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
