//! The unique reward of the deepest vault (design 12, R536): the Totem of
//! Undying is "obtainable nowhere else", so no recipe, loot table, trade
//! or creature drop may give it. The check reads the sources: the item
//! may be named only where the item is defined, used, or paid by a vault.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::fs;
use std::path::{Path, PathBuf};

use haiku_content::{Content, ItemKind};
use haiku_game::{RewardTier, VaultTable};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The files that may name the totem, relative to `crates`: the item row
/// and its kind, the player's use of it at death, a test of the stack
/// size, the vault table, and the painter of a pop, which shows the
/// picture of the item (R580).
const MAY_NAME_IT: [&str; 6] = [
  "content/src/catalog/items/utility.rs",
  "content/src/items/item_kind.rs",
  "items/src/item_stack.rs",
  "player/src/player.rs",
  "game/src/vault_table.rs",
  "render/src/totem_painter.rs",
];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// Every .rs file under `dir`, but not under a `tests` folder.
fn sources(dir: &Path, out: &mut Vec<PathBuf>) {
  for entry in fs::read_dir(dir).expect("a source folder reads") {
    let path = entry.expect("an entry reads").path();
    if path.is_dir() {
      if path.file_name().is_some_and(|n| n != "tests" && n != "target") {
        sources(&path, out);
      }
    } else if path.extension().is_some_and(|e| e == "rs") {
      out.push(path);
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[test]
fn r536_nothing_but_the_vault_gives_the_totem_of_undying() {
  let crates = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
  let mut files = Vec::new();
  for entry in fs::read_dir(&crates).expect("the crates folder reads") {
    let src = entry.expect("an entry reads").path().join("src");
    if src.is_dir() {
      sources(&src, &mut files);
    }
  }
  assert!(files.len() > 500, "the scan found the sources");
  let mut found = Vec::new();
  for file in files {
    let text = fs::read_to_string(&file).expect("a source reads");
    if text.contains("TotemOfUndying") || text.contains("totem_of_undying")
    {
      let rel = file
        .strip_prefix(&crates)
        .expect("under the crates folder")
        .to_string_lossy()
        .replace('\\', "/");
      let rel = rel.trim_start_matches("./").to_owned();
      found.push(rel);
    }
  }
  for rel in &found {
    assert!(
      MAY_NAME_IT.iter().any(|ok| rel.ends_with(ok)),
      "{rel} names the Totem of Undying: it is no longer unique, so the \
reward of the challenge needs another item (R536)"
    );
  }
  assert!(found.len() >= 3, "the scan sees the item itself: {found:?}");
}

#[test]
fn r536_the_unique_reward_is_that_totem() {
  let c = Content::get();
  let list = VaultTable::candidates(RewardTier::Unique, c);
  assert_eq!(list.len(), 1);
  assert_eq!(list[0].def(c).kind, ItemKind::TotemOfUndying);
}
