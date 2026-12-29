//! ChatFile: the file that keeps what the player sent in the chat, so that
//! Up and Down reach it in the next session (R592).
//!
//! `chat_history.txt` lies in the game folder and holds one sent line in
//! each of its lines, in UTF-8, the oldest first. The owner may edit it, so
//! it is read with care: what could not have been sent is left out. He may
//! do so while the game runs, and a second game may run in the same folder,
//! so a sent line is added to what the file holds by then.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::io;
use std::path::{Path, PathBuf};

use haiku_save::write_atomic;

use crate::chat::{MAX_HISTORY, MAX_INPUT_CHARS, SECTION_SIGN};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The name of the file in the game folder.
const FILE_NAME: &str = "chat_history.txt";

/// The mark that some editors put before the first line of a file.
const BYTE_ORDER_MARK: char = '\u{feff}';

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The file of the sent lines, those that it does not have yet, and whether
/// the player knows that it cannot be written.
#[derive(Debug)]
pub(crate) struct ChatFile {
  /// Where the file lies.
  path: PathBuf,
  /// The sent lines that are not in the file yet, the oldest first, each
  /// once: none, unless the last write failed.
  waiting: Vec<String>,
  /// Whether a write that failed was told already.
  told: bool,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl ChatFile {
  /// The file in the folder `game_dir`, which need not exist yet.
  pub(crate) fn new(game_dir: &Path) -> ChatFile {
    ChatFile {
      path: game_dir.join(FILE_NAME),
      waiting: Vec::new(),
      told: false,
    }
  }

  /// The lines of the file, the oldest first: the newest `MAX_HISTORY` that
  /// can be used, each once, at its newest place. There are none while
  /// there is no file.
  ///
  /// # Errors
  ///
  /// Why the file that is there cannot be read, in words.
  pub(crate) fn read(&self) -> Result<Vec<String>, String> {
    match std::fs::read(&self.path) {
      Ok(bytes) => Ok(lines_of(&bytes)),
      Err(error) if error.kind() == io::ErrorKind::NotFound => {
        Ok(Vec::new())
      }
      Err(error) => Err(format!("{}: {error}", self.path.display())),
    }
  }

  /// Adds the line `sent` to the file, as its newest one.
  ///
  /// Returns what to tell the player when that fails, the first time only.
  /// The line waits then, and the next one tries again with both.
  pub(crate) fn add(&mut self, sent: &str) -> Option<String> {
    put_last(&mut self.waiting, sent);
    let Err(reason) = self.write() else {
      self.waiting.clear();
      return None;
    };
    if std::mem::replace(&mut self.told, true) {
      return None;
    }
    Some(format!("The chat history was not saved: {reason}"))
  }

  /// Puts the lines that wait after those that the file holds now, which
  /// another game or the owner may have written since, and drops the oldest
  /// past `MAX_HISTORY`. The file is never half written.
  ///
  /// # Errors
  ///
  /// Why the file cannot be read or written, in words.
  fn write(&self) -> Result<(), String> {
    let mut lines = self.read()?;
    for line in &self.waiting {
      put_last(&mut lines, line);
    }
    let first = lines.len().saturating_sub(MAX_HISTORY);
    let mut text = String::new();
    for line in &lines[first..] {
      text.push_str(line);
      text.push('\n');
    }
    write_atomic(&self.path, text.as_bytes())
      .map_err(|error| error.to_string())
  }
}

/// Puts `line` at the end of `lines`, and takes out an earlier copy of it.
fn put_last(lines: &mut Vec<String>, line: &str) {
  lines.retain(|kept| kept != line);
  lines.push(line.to_string());
}

/// The lines in the bytes of a file that can be used, as `ChatFile::read`
/// gives them.
fn lines_of(bytes: &[u8]) -> Vec<String> {
  let mut lines: Vec<String> = Vec::new();
  // From the newest line back, so that a long file ends the search early.
  for raw in bytes.split(|byte| *byte == b'\n').rev() {
    if lines.len() == MAX_HISTORY {
      break;
    }
    if let Some(line) = usable(raw) {
      if !lines.contains(&line) {
        lines.push(line);
      }
    }
  }
  lines.reverse();
  lines
}

/// The sent line that a line of the file holds, without the space round it
/// and cut to what the edit box takes. None when it is empty, is not in
/// UTF-8, or holds a character that cannot be typed in the chat (L5659).
fn usable(raw: &[u8]) -> Option<String> {
  let text = std::str::from_utf8(raw).ok()?;
  let text = text.trim_start_matches(BYTE_ORDER_MARK).trim();
  if text.chars().any(|c| c.is_control() || c == SECTION_SIGN) {
    return None;
  }
  let cut: String = text.chars().take(MAX_INPUT_CHARS).collect();
  let line = cut.trim_end();
  (!line.is_empty()).then(|| line.to_string())
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use std::fs;

  /// A new scratch folder, emptied first.
  fn scratch(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir()
      .join(format!("haiku_chat_file_{tag}_{}", std::process::id()));
    if dir.exists() {
      fs::remove_dir_all(&dir).expect("the old scratch dir goes");
    }
    fs::create_dir_all(&dir).expect("scratch dir");
    dir
  }

  #[test]
  fn r592_what_is_written_is_read_again() {
    let dir = scratch("again");
    let mut file = ChatFile::new(&dir);
    assert_eq!(file.read(), Ok(Vec::new()), "there is no file yet");
    for line in ["/time set day", "h\u{e9}llo", "/"] {
      assert_eq!(file.add(line), None);
    }
    let text = fs::read_to_string(dir.join("chat_history.txt"));
    let text = text.expect("the file is there");
    assert_eq!(text, "/time set day\nh\u{e9}llo\n/\n");
    let read = ChatFile::new(&dir).read().expect("the file is read");
    assert_eq!(read, ["/time set day", "h\u{e9}llo", "/"]);
    // A line that is there already goes to its newest place.
    assert_eq!(file.add("/time set day"), None);
    let read = file.read().expect("the file is read");
    assert_eq!(read, ["h\u{e9}llo", "/", "/time set day"]);
    let files = fs::read_dir(&dir).expect("the folder is read").count();
    assert_eq!(files, 1, "no temporary file is left");
    fs::remove_dir_all(&dir).expect("the scratch dir goes");
  }

  #[test]
  fn r592_an_edited_file_is_read_with_care() {
    let mut bytes = "\u{feff}/first\r\n\n   \n".as_bytes().to_vec();
    bytes.extend(b"  /seed  \n");
    bytes.extend(b"a\tb\n");
    bytes.extend("\u{a7}4red\n".as_bytes());
    bytes.extend(b"\xFF\xFE\n");
    bytes.extend(b"twice\n/seed\0\ntwice\n");
    bytes.extend("\u{e9}".repeat(300).as_bytes());
    bytes.extend(b"\nlast");
    let lines = lines_of(&bytes);
    let long = "\u{e9}".repeat(256);
    assert_eq!(lines, ["/first", "/seed", "twice", long.as_str(), "last"]);
    assert!(lines_of(b"").is_empty());
    assert!(lines_of(b"\n\n").is_empty());
  }

  #[test]
  fn r592_the_newest_thousand_lines_of_a_long_file_are_kept() {
    let text: String = (0..1_500).map(|i| format!("line {i}\n")).collect();
    let lines = lines_of(text.as_bytes());
    assert_eq!(lines.len(), 1_000);
    assert_eq!(lines[0], "line 500");
    assert_eq!(lines[999], "line 1499");
    // One more line takes the place of the oldest.
    let dir = scratch("thousand");
    let mut file = ChatFile::new(&dir);
    fs::write(dir.join("chat_history.txt"), &text).expect("a long file");
    assert_eq!(file.add("new"), None);
    let lines = file.read().expect("the file is read");
    assert_eq!(lines.len(), 1_000);
    assert_eq!(lines[0], "line 501");
    assert_eq!(lines[999], "new");
    fs::remove_dir_all(&dir).expect("the scratch dir goes");
  }

  #[test]
  fn r592_what_others_wrote_to_the_file_meanwhile_stays() {
    let dir = scratch("others");
    let (mut first, mut second) = (ChatFile::new(&dir), ChatFile::new(&dir));
    // Two games run in one folder.
    assert_eq!(first.add("a"), None);
    assert_eq!(first.add("b"), None);
    assert_eq!(second.add("x"), None);
    let lines = first.read().expect("the file is read");
    assert_eq!(lines, ["a", "b", "x"]);
    // The owner takes two lines out and writes one of his own.
    let path = dir.join("chat_history.txt");
    fs::write(&path, "b\n/mine").expect("the file is edited");
    assert_eq!(first.add("c"), None);
    let text = fs::read_to_string(&path).expect("the file is there");
    assert_eq!(text, "b\n/mine\nc\n");
    fs::remove_dir_all(&dir).expect("the scratch dir goes");
  }

  #[test]
  fn r592_a_file_that_cannot_be_written_is_told_once() {
    let dir = scratch("told");
    let mut file = ChatFile::new(&dir);
    // A folder stands where the file goes, so nothing can be read there.
    let place = dir.join("chat_history.txt");
    fs::create_dir(&place).expect("a folder in the way");
    assert!(file.read().is_err(), "a folder is no file");
    let told = file.add("a").expect("the line is not kept");
    assert!(told.contains("was not saved"), "{told}");
    fs::remove_dir(&place).expect("the folder goes");
    // One stands where the new file is written before it is renamed.
    let temp = dir.join("chat_history.txt.tmp");
    fs::create_dir(&temp).expect("a folder in the way");
    assert_eq!(file.add("b"), None, "told already");
    assert!(!place.exists(), "nothing was written");
    fs::remove_dir(&temp).expect("the folder goes");
    // The next line that can be written takes those before it along.
    assert_eq!(file.add("c"), None);
    let lines = file.read().expect("the file is read");
    assert_eq!(lines, ["a", "b", "c"]);
    fs::remove_dir_all(&dir).expect("the scratch dir goes");
  }
}
