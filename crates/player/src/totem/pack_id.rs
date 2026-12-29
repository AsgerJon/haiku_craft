//! PackId: the full name of a file or a folder of a resource pack (R580).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::fmt;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The full name of a file or a folder of a resource pack, written
/// `<namespace>:<path>`. It stands for `assets/<namespace>/<path>` in
/// every pack of the stack (the README, "Frames").
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct PackId {
  /// The folder under `assets`.
  namespace: String,
  /// The path under the namespace, without a slash at its end.
  path: String,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl PackId {
  /// Reads the name `text`. A slash at its end is dropped, so that a
  /// folder may be written with one.
  ///
  /// # Errors
  ///
  /// The reason, when `text` has no namespace, or when it is no path that
  /// stays inside the folder of its namespace.
  pub fn parse(text: &str) -> Result<PackId, String> {
    let Some((namespace, path)) = text.split_once(':') else {
      return Err(format!("\"{text}\" names no namespace"));
    };
    let path = path.trim_end_matches('/');
    let plain = |part: &str| {
      !part.is_empty()
        && part != "."
        && part != ".."
        && !part.chars().any(|c| c == '\\' || c == ':' || c.is_control())
    };
    let inside = !namespace.contains('/')
      && plain(namespace)
      && path.split('/').all(plain);
    if !inside {
      return Err(format!("\"{text}\" is no path inside a pack"));
    }
    Ok(PackId {
      namespace: namespace.to_string(),
      path: path.to_string(),
    })
  }

  /// The folder under `assets`.
  pub fn namespace(&self) -> &str {
    &self.namespace
  }

  /// The path under the namespace.
  pub fn path(&self) -> &str {
    &self.path
  }

  /// The path from the folder of a pack, `assets/<namespace>/<path>`.
  pub fn in_pack(&self) -> String {
    format!("assets/{}/{}", self.namespace, self.path)
  }
}

impl fmt::Display for PackId {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    write!(f, "{}:{}", self.namespace, self.path)
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r580_a_full_name_gives_its_place_in_a_pack() {
    let id = PackId::parse("trollingofundying:textures/totem_animations/x/")
      .expect("a folder");
    assert_eq!(id.namespace(), "trollingofundying");
    assert_eq!(id.path(), "textures/totem_animations/x");
    let place = "assets/trollingofundying/textures/totem_animations/x";
    assert_eq!(id.in_pack(), place);
    let text = "trollingofundying:textures/totem_animations/x";
    assert_eq!(id.to_string(), text);
  }

  #[test]
  fn r580_a_name_never_leaves_its_pack() {
    for text in [
      "textures/x.png",
      ":textures/x.png",
      "a:",
      "a:/etc/x.png",
      "a:../b/x.png",
      "a:textures/./x.png",
      "a:textures//x.png",
      "a:textures\\x.png",
      "a:b:c",
      "..:x.png",
      "a/b:x.png",
    ] {
      assert!(PackId::parse(text).is_err(), "{text}");
    }
  }
}
