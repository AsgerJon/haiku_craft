//! TexturePackSource: reads the PNG files of the folders of a resource pack
//! stack, and single files of it (spec 11.7, R195).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::resource_pack_stack::ResourcePackStack;
use crate::texture_pack_error::TexturePackError;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The folder of every texture, from the root of a pack (R195).
pub(crate) const TEXTURES_FOLDER: &str = "assets/minecraft/textures";

/// The folder of block textures, from the root of a pack (spec 11.7.2,
/// R149). Only this namespace is read; other namespaces are not used.
pub(crate) const BLOCK_FOLDER: &str = "assets/minecraft/textures/block";

/// The folder of item textures, from the root of a pack (spec 11.7.2,
/// R152). Only this namespace is read.
pub(crate) const ITEM_FOLDER: &str = "assets/minecraft/textures/item";

/// The suffix of a texture file name (R149).
const PNG_SUFFIX: &str = ".png";

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The `(file name, bytes)` pairs of one texture folder, sorted by name.
pub(crate) type PackFiles = Vec<(String, Vec<u8>)>;

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The block and item files of the stack `stack`, each merged over its
/// layers, sorted by name.
///
/// # Errors
///
/// `Io` when a read fails.
pub(crate) fn read_pack_files(
  stack: &ResourcePackStack,
) -> Result<(PackFiles, PackFiles), TexturePackError> {
  let blocks = merged_folder(stack, BLOCK_FOLDER)?;
  let items = merged_folder(stack, ITEM_FOLDER)?;
  Ok((blocks, items))
}

/// The PNG files directly in `folder` over every layer of `stack`. The
/// layer that comes first gives the bytes of a name it has, and the files
/// are sorted by name.
///
/// # Errors
///
/// `Io` when a read fails.
pub(crate) fn merged_folder(
  stack: &ResourcePackStack,
  folder: &str,
) -> Result<PackFiles, TexturePackError> {
  let mut by_name: BTreeMap<String, Vec<u8>> = BTreeMap::new();
  for layer in stack.layers() {
    for (name, bytes) in read_folder(layer, folder)? {
      by_name.entry(name).or_insert(bytes);
    }
  }
  Ok(by_name.into_iter().collect())
}

/// The bytes of the file `relative` to the pack root, from the first layer
/// of `stack` that has it, or None when no layer has it.
///
/// # Errors
///
/// `Io` when a read fails.
pub(crate) fn layer_file(
  stack: &ResourcePackStack,
  relative: &str,
) -> Result<Option<Vec<u8>>, TexturePackError> {
  let Some(path) = layer_path(stack, relative) else {
    return Ok(None);
  };
  let bytes = fs::read(&path).map_err(|source| io_error(&path, source))?;
  Ok(Some(bytes))
}

/// The path of the file `relative` in the first layer of `stack` that has
/// it, or None when no layer has it (R580).
pub(crate) fn layer_path(
  stack: &ResourcePackStack,
  relative: &str,
) -> Option<PathBuf> {
  let mut paths = stack.layers().iter().map(|layer| layer.join(relative));
  paths.find(|path| path.is_file())
}

/// The place in `stack` of the first layer that has the file `relative`,
/// or None when no layer has it (R565). Two pictures that belong together
/// come from one layer when their places are equal.
pub(crate) fn first_layer(
  stack: &ResourcePackStack,
  relative: &str,
) -> Option<usize> {
  let has = |layer: &PathBuf| layer.join(relative).is_file();
  stack.layers().iter().position(has)
}

/// The PNG files directly inside `folder` under the pack folder `path`,
/// sorted by name. A folder the pack does not have gives no files.
/// Subfolders and other files are not read.
fn read_folder(
  path: &Path,
  folder: &str,
) -> Result<PackFiles, TexturePackError> {
  let mut files = Vec::new();
  for (name, file) in list_folder(path, folder, PNG_SUFFIX)? {
    let bytes = fs::read(&file).map_err(|source| io_error(&file, source))?;
    files.push((name, bytes));
  }
  Ok(files)
}

/// The names and the paths of the files directly inside `folder` under
/// the pack folder `path` whose names end in `suffix`, sorted by name
/// (R580). A folder the pack does not have gives no files, and subfolders
/// are not looked into.
///
/// # Errors
///
/// `Io` when the folder cannot be read, or a file in it has a name that
/// is not UTF-8.
pub(crate) fn list_folder(
  path: &Path,
  folder: &str,
  suffix: &str,
) -> Result<Vec<(String, PathBuf)>, TexturePackError> {
  let dir = path.join(folder);
  if !dir.is_dir() {
    return Ok(Vec::new());
  }
  let entries =
    fs::read_dir(&dir).map_err(|source| io_error(&dir, source))?;
  let mut files = Vec::new();
  for entry in entries {
    let entry = entry.map_err(|source| io_error(&dir, source))?;
    let file_path = entry.path();
    if !file_path.is_file() {
      continue;
    }
    let name =
      file_path
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or_else(|| {
          io_error(
            &file_path,
            io::Error::new(io::ErrorKind::InvalidData, "name is not UTF-8"),
          )
        })?;
    if !name.ends_with(suffix) {
      continue;
    }
    files.push((name.to_string(), file_path));
  }
  files.sort_by(|a, b| a.0.cmp(&b.0));
  Ok(files)
}

/// The error for a read of `path` that failed with `source`.
fn io_error(path: &Path, source: io::Error) -> TexturePackError {
  TexturePackError::Io {
    path: path.to_path_buf(),
    source,
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  /// A clean scratch folder named after `name` in the temp directory.
  fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir()
      .join(format!("haiku_pack_src_{}_{name}", std::process::id()));
    if dir.exists() {
      fs::remove_dir_all(&dir).expect("clear the scratch folder");
    }
    fs::create_dir_all(&dir).expect("make the scratch folder");
    dir
  }

  /// A stack of the single folder `dir`.
  fn one(dir: &Path) -> ResourcePackStack {
    ResourcePackStack::new(vec![dir.to_path_buf()]).expect("a pack")
  }

  /// Names of `files`, in order.
  fn names(files: &PackFiles) -> Vec<String> {
    files.iter().map(|f| f.0.clone()).collect()
  }

  #[test]
  fn folder_reads_only_pngs_directly_in_the_block_folder() {
    let dir = scratch("folder_only_pngs");
    let block = dir.join(BLOCK_FOLDER);
    fs::create_dir_all(block.join("sub")).expect("make the folders");
    fs::write(block.join("stone.png"), b"a").expect("write stone");
    fs::write(block.join("stone.mcmeta"), b"b").expect("write meta");
    fs::write(block.join("sub").join("deep.png"), b"c").expect("write deep");
    let result = read_pack_files(&one(&dir));
    fs::remove_dir_all(&dir).expect("remove the scratch folder");
    let (blocks, items) = result.expect("the folder reads");
    assert_eq!(names(&blocks), vec!["stone.png".to_string()]);
    assert!(items.is_empty());
  }

  #[test]
  fn an_item_only_pack_reads_its_items() {
    let dir = scratch("item_only");
    let item = dir.join(ITEM_FOLDER);
    fs::create_dir_all(&item).expect("make the item folder");
    fs::write(item.join("wooden_pickaxe.png"), b"p").expect("write item");
    let result = read_pack_files(&one(&dir));
    fs::remove_dir_all(&dir).expect("remove the scratch folder");
    let (blocks, items) = result.expect("the item folder reads");
    assert!(blocks.is_empty());
    assert_eq!(names(&items), vec!["wooden_pickaxe.png".to_string()]);
  }

  #[test]
  fn the_first_layer_gives_the_bytes_of_a_name_it_has() {
    let first = scratch("order_first");
    let second = scratch("order_second");
    let first_block = first.join(BLOCK_FOLDER);
    let second_block = second.join(BLOCK_FOLDER);
    fs::create_dir_all(&first_block).expect("make the first folder");
    fs::create_dir_all(&second_block).expect("make the second folder");
    fs::write(first_block.join("stone.png"), b"first").expect("write one");
    fs::write(second_block.join("stone.png"), b"second").expect("write two");
    fs::write(second_block.join("dirt.png"), b"dirt").expect("write dirt");
    let stack = ResourcePackStack::new(vec![first.clone(), second.clone()])
      .expect("two packs");
    let result = read_pack_files(&stack);
    fs::remove_dir_all(&first).expect("remove the first folder");
    fs::remove_dir_all(&second).expect("remove the second folder");
    let (blocks, _) = result.expect("both folders read");
    assert_eq!(
      blocks,
      vec![
        ("dirt.png".to_string(), b"dirt".to_vec()),
        ("stone.png".to_string(), b"first".to_vec()),
      ]
    );
  }

  #[test]
  fn a_file_the_first_layer_lacks_falls_back_to_the_next() {
    let first = scratch("fallback_first");
    let second = scratch("fallback_second");
    let second_gui = second.join(TEXTURES_FOLDER).join("gui");
    fs::create_dir_all(&second_gui).expect("make the gui folder");
    fs::create_dir_all(first.join(TEXTURES_FOLDER)).expect("first textures");
    fs::write(second_gui.join("crosshair.png"), b"cross").expect("write");
    let stack = ResourcePackStack::new(vec![first.clone(), second.clone()])
      .expect("two packs");
    let found =
      layer_file(&stack, "assets/minecraft/textures/gui/crosshair.png");
    let missing =
      layer_file(&stack, "assets/minecraft/textures/gui/none.png");
    fs::remove_dir_all(&first).expect("remove the first folder");
    fs::remove_dir_all(&second).expect("remove the second folder");
    assert_eq!(found.expect("reads"), Some(b"cross".to_vec()));
    assert_eq!(missing.expect("reads"), None);
  }

  #[test]
  fn a_plain_file_is_not_a_pack() {
    let dir = scratch("plain_file");
    let file = dir.join("notes.txt");
    fs::write(&file, b"text").expect("write the file");
    let result = ResourcePackStack::new(vec![file]);
    fs::remove_dir_all(&dir).expect("remove the scratch folder");
    assert!(matches!(result, Err(TexturePackError::NotAPack { .. })));
  }

  #[test]
  fn folder_without_textures_is_refused() {
    let dir = scratch("no_textures");
    let result = ResourcePackStack::new(vec![dir.clone()]);
    fs::remove_dir_all(&dir).expect("remove the scratch folder");
    assert!(matches!(result, Err(TexturePackError::NoTextures { .. })));
  }
}
