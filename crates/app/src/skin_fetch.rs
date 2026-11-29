//! SkinFetch: a player's skin from Mojang's servers, kept in the game
//! folder (R162).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::fs;
use std::io;
use std::path::Path;
use std::time::Duration;

use base64::Engine;
use haiku_render::Skin;
use serde_json::Value;

use crate::app_error::AppError;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The lookup of a user name, which answers with the user's id (R162).
const PROFILE_URL: &str = "https://api.mojang.com/users/profiles/minecraft/";

/// The profile of an id, which carries the skin as a base64 JSON value
/// (R162).
const SESSION_URL: &str =
  "https://sessionserver.mojang.com/session/minecraft/profile/";

/// The host and path that the skin address must start with (R162).
const TEXTURE_PREFIXES: [&str; 2] = [
  "http://textures.minecraft.net/texture/",
  "https://textures.minecraft.net/texture/",
];

/// The address the skin is downloaded from, over HTTPS (R162).
const TEXTURE_HTTPS: &str = "https://textures.minecraft.net/texture/";

/// The identity the requests announce. A generic name, so that no
/// personal detail goes to the servers (R162).
const USER_AGENT: &str = "haiku-craft";

/// The longest wait for one response, in seconds (own choice, R162).
const TIMEOUT_SECS: u64 = 15;

/// The longest Minecraft user name, in characters (R162).
const NAME_MAX_LEN: usize = 16;

/// The length of a profile id: 32 hexadecimal digits without dashes.
const ID_LEN: usize = 32;

/// The folder of fetched skins, inside the game folder (R162).
pub const SKIN_FOLDER: &str = "skins";

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The skin of the Minecraft user `name` (R162).
///
/// A skin already kept in the skins folder of `game_dir` is read from
/// there, with no request. Otherwise the skin is fetched from Mojang's
/// servers and kept in the folder, so a later start needs no network. To
/// fetch a changed skin again, delete its file.
///
/// # Errors
///
/// `Skin` when the name is not a Minecraft user name, when a request
/// fails, when the server's answer is not the expected one, or when the
/// skin is not a 64 by 64 PNG. `Io` when the skins folder cannot be
/// written.
pub fn load_skin(name: &str, game_dir: &Path) -> Result<Skin, AppError> {
  check_name(name)?;
  let cache = game_dir.join(SKIN_FOLDER).join(format!("{name}.png"));
  match fs::read(&cache) {
    Ok(bytes) => return skin_of(&bytes),
    Err(source) if source.kind() == io::ErrorKind::NotFound => {}
    Err(source) => {
      return Err(AppError::Io {
        path: cache,
        source,
      });
    }
  }
  let agent = agent();
  let profile = get_json(&agent, &format!("{PROFILE_URL}{name}"))?;
  let id = id_of(&profile)?;
  let session = get_json(&agent, &format!("{SESSION_URL}{id}"))?;
  let address = skin_address(&session)?;
  let bytes = get_bytes(&agent, &address)?;
  let skin = skin_of(&bytes)?;
  if let Some(folder) = cache.parent() {
    fs::create_dir_all(folder).map_err(|source| AppError::Io {
      path: folder.to_path_buf(),
      source,
    })?;
  }
  fs::write(&cache, &bytes).map_err(|source| AppError::Io {
    path: cache.clone(),
    source,
  })?;
  Ok(skin)
}

/// Refuses a `name` that is not a Minecraft user name: 1 to 16 letters,
/// digits, or underscores. A name is put in an address, so nothing else
/// is allowed (R162).
fn check_name(name: &str) -> Result<(), AppError> {
  let valid = (1..=NAME_MAX_LEN).contains(&name.len())
    && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
  if valid {
    Ok(())
  } else {
    Err(AppError::Skin {
      reason: format!("{name:?} is not a Minecraft user name"),
    })
  }
}

/// The HTTP agent of the requests, with the timeout and the identity of
/// `USER_AGENT`.
fn agent() -> ureq::Agent {
  let config = ureq::Agent::config_builder()
    .timeout_global(Some(Duration::from_secs(TIMEOUT_SECS)))
    .user_agent(USER_AGENT)
    .build();
  ureq::Agent::new_with_config(config)
}

/// The body of a GET of `url`, read as bytes.
///
/// # Errors
///
/// `Skin` when the request fails or the status is not a success.
fn get_bytes(agent: &ureq::Agent, url: &str) -> Result<Vec<u8>, AppError> {
  let failed = |reason: String| AppError::Skin {
    reason: format!("{url}: {reason}"),
  };
  let mut response = agent
    .get(url)
    .call()
    .map_err(|err| failed(err.to_string()))?;
  response
    .body_mut()
    .read_to_vec()
    .map_err(|err| failed(err.to_string()))
}

/// The body of a GET of `url`, read as JSON.
///
/// # Errors
///
/// As `get_bytes`, and `Skin` when the body is not JSON.
fn get_json(agent: &ureq::Agent, url: &str) -> Result<Value, AppError> {
  let bytes = get_bytes(agent, url)?;
  serde_json::from_slice(&bytes).map_err(|err| AppError::Skin {
    reason: format!("{url} did not answer with JSON: {err}"),
  })
}

/// The profile id in a lookup answer.
///
/// # Errors
///
/// `Skin` when the answer has no id of 32 hexadecimal digits.
fn id_of(profile: &Value) -> Result<String, AppError> {
  let id = profile.get("id").and_then(Value::as_str).filter(|id| {
    id.len() == ID_LEN && id.bytes().all(|b| b.is_ascii_hexdigit())
  });
  match id {
    Some(id) => Ok(id.to_string()),
    None => Err(AppError::Skin {
      reason: "the lookup has no valid profile id".to_string(),
    }),
  }
}

/// The address of the skin in a session answer.
///
/// The answer carries a `textures` property whose base64 value is JSON
/// with the skin's address. The address is taken only when it is on
/// Mojang's texture host, and it is then fetched over HTTPS (R162).
///
/// # Errors
///
/// `Skin` when there is no textures property, the value is not base64 or
/// not JSON, the account has no skin, or the address is not on the host.
fn skin_address(session: &Value) -> Result<String, AppError> {
  let reason = |why: &str| AppError::Skin {
    reason: format!("the profile {why}"),
  };
  let properties = session
    .get("properties")
    .and_then(Value::as_array)
    .ok_or_else(|| reason("has no properties"))?;
  let textures = properties
    .iter()
    .find(|p| p.get("name").and_then(Value::as_str) == Some("textures"))
    .and_then(|p| p.get("value").and_then(Value::as_str))
    .ok_or_else(|| reason("has no textures property"))?;
  let decoded = base64::engine::general_purpose::STANDARD
    .decode(textures)
    .map_err(|_| reason("textures value is not base64"))?;
  let value: Value = serde_json::from_slice(&decoded)
    .map_err(|_| reason("textures value is not JSON"))?;
  let address = value
    .get("textures")
    .and_then(|t| t.get("SKIN"))
    .and_then(|s| s.get("url"))
    .and_then(Value::as_str)
    .ok_or_else(|| reason("has no skin"))?;
  let path = TEXTURE_PREFIXES
    .iter()
    .find_map(|prefix| address.strip_prefix(prefix))
    .ok_or_else(|| reason("skin is not on the texture host"))?;
  Ok(format!("{TEXTURE_HTTPS}{path}"))
}

/// The skin of PNG `bytes`.
///
/// # Errors
///
/// `Skin` when the bytes are not a 64 by 64 PNG the loader reads.
fn skin_of(bytes: &[u8]) -> Result<Skin, AppError> {
  Skin::from_png(bytes).map_err(|err| AppError::Skin {
    reason: format!("the skin file: {err}"),
  })
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use std::process;

  #[test]
  fn a_user_name_is_letters_digits_and_underscores() {
    assert!(check_name("AsgerJon").is_ok());
    assert!(check_name("a_1").is_ok());
    assert!(check_name("").is_err());
    assert!(check_name("seventeen_chars_x").is_err());
    assert!(check_name("a/b").is_err());
    assert!(check_name("a b").is_err());
  }

  #[test]
  fn a_profile_id_must_be_32_hex_digits() {
    let good =
      serde_json::json!({ "id": "c9247ce765f247259288293b5340657b" });
    assert!(id_of(&good).is_ok());
    let short = serde_json::json!({ "id": "c924" });
    assert!(id_of(&short).is_err());
    let none = serde_json::json!({ "name": "AsgerJon" });
    assert!(id_of(&none).is_err());
  }

  /// A session answer whose skin is at `address`, as Mojects's servers
  /// give it.
  fn session_with(address: &str) -> Value {
    let inner =
      format!(r#"{{"textures":{{"SKIN":{{"url":"{address}"}}}}}}"#);
    let value = base64::engine::general_purpose::STANDARD.encode(inner);
    serde_json::json!({
      "properties": [{ "name": "textures", "value": value }]
    })
  }

  #[test]
  fn the_skin_address_is_read_and_moved_to_https() {
    let session =
      session_with("http://textures.minecraft.net/texture/abc123");
    assert_eq!(
      skin_address(&session).expect("an address"),
      "https://textures.minecraft.net/texture/abc123"
    );
  }

  #[test]
  fn an_address_off_the_texture_host_is_refused() {
    let session = session_with("https://example.com/texture/abc123");
    assert!(skin_address(&session).is_err());
  }

  #[test]
  fn a_cached_skin_is_read_without_a_request() {
    let root = std::env::temp_dir()
      .join(format!("haiku_craft_skin_test_{}", process::id()));
    let folder = root.join(SKIN_FOLDER);
    fs::create_dir_all(&folder).expect("a test folder");
    let frame = haiku_render::Framebuffer::new(64, 64);
    haiku_render::write_png(&frame, &folder.join("Cached.png"))
      .expect("a test skin");
    let loaded = load_skin("Cached", &root);
    let removed = fs::remove_dir_all(&root);
    assert!(loaded.is_ok(), "the cached skin: {loaded:?}");
    assert!(removed.is_ok());
  }
}
