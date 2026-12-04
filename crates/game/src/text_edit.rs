//! TextEdit: the text of an edit box, with a caret, a selection, undo and
//! redo, and the standard editing keys (CUA; issue cua).
//!
//! Positions count characters, so a letter outside ASCII is one step. The
//! keys are: Left and Right, by word with Control; Home and End; Backspace
//! and Delete, by word with Control; Ctrl+A to select all; Ctrl+Z to undo;
//! Ctrl+Y or Ctrl+Shift+Z to redo. Shift with a movement key extends the
//! selection. Typed text and a paste replace the selection. Copy, cut and
//! paste use the game's clipboard, so the game handles those keys.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::key::Key;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Edits kept for undo (APPROX: the issue asks for undo, the count is ours).
const UNDO_LIMIT: usize = 100;

/// The characters a menu's edit box holds (APPROX: the chat's limit of
/// 256, which the menus now share; the spec gives no limit for names).
pub const MAX_FIELD_CHARS: usize = 256;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The modifier keys held with a key press: Shift and Control.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Modifiers {
  /// Shift is held.
  pub shift: bool,
  /// Control is held.
  pub control: bool,
}

impl Modifiers {
  /// No modifier held.
  pub const NONE: Modifiers = Modifiers {
    shift: false,
    control: false,
  };

  /// The modifiers with Shift and Control as given.
  pub fn new(shift: bool, control: bool) -> Modifiers {
    Modifiers { shift, control }
  }
}

/// One state of the text, kept for undo and redo.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Snapshot {
  /// The text.
  text: String,
  /// The caret, in characters.
  caret: usize,
  /// The other end of the selection, in characters.
  anchor: usize,
}

/// The editable text of a box (CUA; issue cua).
///
/// The selection runs between `anchor` and `caret`; the two are equal when
/// nothing is selected.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TextEdit {
  /// The text.
  text: String,
  /// The caret, in characters from 0 to the length.
  caret: usize,
  /// The other end of the selection, in characters.
  anchor: usize,
  /// The most characters the text may hold.
  max_chars: usize,
  /// The states before each edit, the newest last, at most UNDO_LIMIT.
  undo: Vec<Snapshot>,
  /// The states undone, the newest last.
  redo: Vec<Snapshot>,
  /// Whether the last edit was a typed character, which joins the next.
  typing: bool,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// Whether `c` belongs to a word, for the word keys.
fn is_word(c: char) -> bool {
  c.is_alphanumeric() || c == '_'
}

impl TextEdit {
  /// A box holding `text`, with the caret at the end and nothing selected.
  ///
  /// # Panics
  ///
  /// When `text` holds more than `max_chars` characters.
  pub fn new(text: &str, max_chars: usize) -> TextEdit {
    let len = text.chars().count();
    assert!(
      len <= max_chars,
      "text of {len} characters exceeds the box of {max_chars}"
    );
    TextEdit {
      text: text.to_string(),
      caret: len,
      anchor: len,
      max_chars,
      undo: Vec::new(),
      redo: Vec::new(),
      typing: false,
    }
  }

  /// The text.
  pub fn text(&self) -> &str {
    &self.text
  }

  /// The caret, in characters from 0 to the length.
  pub fn caret(&self) -> usize {
    self.caret
  }

  /// The selected characters as a start and an end (exclusive), or `None`
  /// when nothing is selected.
  pub fn selection(&self) -> Option<(usize, usize)> {
    let (start, end) = self.span();
    (start != end).then_some((start, end))
  }

  /// Replaces the whole text with `text`, cut to the box's length, with the
  /// caret at the end. The undo history is cleared.
  pub fn set_text(&mut self, text: &str) {
    self.text = text.chars().take(self.max_chars).collect();
    self.caret = self.chars();
    self.anchor = self.caret;
    self.undo.clear();
    self.redo.clear();
    self.typing = false;
  }

  /// Types `c` over the selection, at the caret. Returns false, and changes
  /// nothing, for a control character or when the box is full.
  pub fn type_char(&mut self, c: char) -> bool {
    if c.is_control() {
      return false;
    }
    self.replace_selection(&c.to_string(), true)
  }

  /// Pastes the first line of `text` over the selection, without its
  /// control characters. Returns false when nothing is left to paste.
  pub fn paste(&mut self, text: &str) -> bool {
    let first: String = text
      .lines()
      .next()
      .unwrap_or("")
      .chars()
      .filter(|c| !c.is_control())
      .collect();
    self.replace_selection(&first, false)
  }

  /// The selected text, or `None` when nothing is selected.
  pub fn copy(&self) -> Option<String> {
    self.selection().map(|(start, end)| self.slice(start, end))
  }

  /// Removes the selected text and returns it, or `None` when nothing is
  /// selected.
  pub fn cut(&mut self) -> Option<String> {
    let text = self.copy()?;
    let (start, end) = self.span();
    self.delete_range(start, end);
    Some(text)
  }

  /// Applies an editing or movement key. Returns true when the key is one
  /// of this type's keys, false for any other.
  pub fn key(&mut self, key: Key, mods: Modifiers) -> bool {
    match key {
      Key::Left => {
        let to = match self.selection() {
          Some((start, _)) if !mods.shift => start,
          _ if mods.control => self.word_start(self.caret),
          _ => self.caret.saturating_sub(1),
        };
        self.move_to(to, mods.shift);
      }
      Key::Right => {
        let to = match self.selection() {
          Some((_, end)) if !mods.shift => end,
          _ if mods.control => self.word_end(self.caret),
          _ => (self.caret + 1).min(self.chars()),
        };
        self.move_to(to, mods.shift);
      }
      Key::Home => self.move_to(0, mods.shift),
      Key::End => self.move_to(self.chars(), mods.shift),
      Key::Backspace => match self.selection() {
        Some((start, end)) => self.delete_range(start, end),
        None => {
          let from = if mods.control {
            self.word_start(self.caret)
          } else {
            self.caret.saturating_sub(1)
          };
          if from < self.caret {
            self.delete_range(from, self.caret);
          }
        }
      },
      Key::Delete => match self.selection() {
        Some((start, end)) => self.delete_range(start, end),
        None => {
          let to = if mods.control {
            self.word_end(self.caret)
          } else {
            (self.caret + 1).min(self.chars())
          };
          if to > self.caret {
            self.delete_range(self.caret, to);
          }
        }
      },
      Key::A if mods.control => {
        self.anchor = 0;
        self.caret = self.chars();
        self.typing = false;
      }
      Key::Z if mods.control && !mods.shift => self.undo(),
      Key::Y if mods.control => self.redo(),
      Key::Z if mods.control && mods.shift => self.redo(),
      _ => return false,
    }
    true
  }

  /// The characters in the text.
  fn chars(&self) -> usize {
    self.text.chars().count()
  }

  /// The start and the end of the selection, or the caret twice.
  fn span(&self) -> (usize, usize) {
    (self.caret.min(self.anchor), self.caret.max(self.anchor))
  }

  /// The byte offset of character `index`, or the length past the end.
  fn byte_at(&self, index: usize) -> usize {
    self
      .text
      .char_indices()
      .nth(index)
      .map_or(self.text.len(), |(byte, _)| byte)
  }

  /// The characters from `start` up to `end`.
  fn slice(&self, start: usize, end: usize) -> String {
    self.text[self.byte_at(start)..self.byte_at(end)].to_string()
  }

  /// Moves the caret to `to`, and the selection's other end with it when
  /// Shift is held. A movement ends any run of typed characters.
  fn move_to(&mut self, to: usize, shift: bool) {
    self.caret = to;
    if !shift {
      self.anchor = to;
    }
    self.typing = false;
  }

  /// The start of the word before `pos`: spaces and punctuation are
  /// skipped, then the word.
  fn word_start(&self, pos: usize) -> usize {
    let chars: Vec<char> = self.text.chars().collect();
    let mut i = pos.min(chars.len());
    while i > 0 && !is_word(chars[i - 1]) {
      i -= 1;
    }
    while i > 0 && is_word(chars[i - 1]) {
      i -= 1;
    }
    i
  }

  /// The end of the word after `pos`: spaces and punctuation are skipped,
  /// then the word.
  fn word_end(&self, pos: usize) -> usize {
    let chars: Vec<char> = self.text.chars().collect();
    let mut i = pos.min(chars.len());
    while i < chars.len() && !is_word(chars[i]) {
      i += 1;
    }
    while i < chars.len() && is_word(chars[i]) {
      i += 1;
    }
    i
  }

  /// Records the state before an edit for undo. A typed character joins
  /// the run of typed characters before it, so one undo takes the run back.
  /// Any edit clears the redo history.
  fn record(&mut self, typing: bool) {
    if !(typing && self.typing) {
      self.undo.push(Snapshot {
        text: self.text.clone(),
        caret: self.caret,
        anchor: self.anchor,
      });
      if self.undo.len() > UNDO_LIMIT {
        self.undo.remove(0);
      }
    }
    self.redo.clear();
    self.typing = typing;
  }

  /// Replaces the selection, or inserts at the caret, with `with` cut to
  /// the room the box has left. Returns false, changing nothing, when no
  /// character fits.
  fn replace_selection(&mut self, with: &str, typing: bool) -> bool {
    let (start, end) = self.span();
    let kept = self.chars() - (end - start);
    let room = self.max_chars.saturating_sub(kept);
    let with: String = with.chars().take(room).collect();
    if with.is_empty() {
      return false;
    }
    self.record(typing);
    self.replace_range(start, end, &with);
    true
  }

  /// Deletes the characters from `start` to `end`, for undo as one edit.
  fn delete_range(&mut self, start: usize, end: usize) {
    self.record(false);
    self.replace_range(start, end, "");
  }

  /// Replaces the characters from `start` to `end` with `with`, and puts
  /// the caret after it with nothing selected.
  fn replace_range(&mut self, start: usize, end: usize, with: &str) {
    let from = self.byte_at(start);
    let to = self.byte_at(end);
    self.text.replace_range(from..to, with);
    self.caret = start + with.chars().count();
    self.anchor = self.caret;
  }

  /// Undoes the last edit, keeping the state for redo.
  fn undo(&mut self) {
    if let Some(state) = self.undo.pop() {
      self.redo.push(self.snapshot());
      self.restore(state);
    }
  }

  /// Redoes the last undone edit, keeping the state for undo.
  fn redo(&mut self) {
    if let Some(state) = self.redo.pop() {
      self.undo.push(self.snapshot());
      self.restore(state);
    }
  }

  /// The current state, for undo or redo.
  fn snapshot(&self) -> Snapshot {
    Snapshot {
      text: self.text.clone(),
      caret: self.caret,
      anchor: self.anchor,
    }
  }

  /// Makes `state` the current state. An undo or redo ends a typed run.
  fn restore(&mut self, state: Snapshot) {
    self.text = state.text;
    self.caret = state.caret;
    self.anchor = state.anchor;
    self.typing = false;
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  const NONE: Modifiers = Modifiers::NONE;
  const SHIFT: Modifiers = Modifiers {
    shift: true,
    control: false,
  };
  const CONTROL: Modifiers = Modifiers {
    shift: false,
    control: true,
  };
  const SHIFT_CONTROL: Modifiers = Modifiers {
    shift: true,
    control: true,
  };

  fn typed(text: &str) -> TextEdit {
    let mut edit = TextEdit::new("", 64);
    for c in text.chars() {
      assert!(edit.type_char(c), "{c:?} was refused");
    }
    edit
  }

  #[test]
  fn issue_cua_typing_and_backspace_edit_at_the_caret() {
    let mut edit = typed("ab");
    assert_eq!(edit.text(), "ab");
    assert!(edit.key(Key::Backspace, NONE));
    assert_eq!(edit.text(), "a");
    assert_eq!(edit.caret(), 1);
  }

  #[test]
  fn issue_cua_a_letter_outside_ascii_is_one_step() {
    let mut edit = typed("æå");
    assert_eq!(edit.caret(), 2);
    edit.key(Key::Left, NONE);
    assert!(edit.type_char('ø'));
    assert_eq!(edit.text(), "æøå");
    edit.key(Key::Backspace, NONE);
    edit.key(Key::Backspace, NONE);
    assert_eq!(edit.text(), "å");
  }

  #[test]
  fn issue_cua_shift_extends_the_selection_and_typing_replaces_it() {
    let mut edit = typed("hello world");
    edit.key(Key::Left, CONTROL);
    assert_eq!(edit.caret(), 6);
    edit.key(Key::Right, SHIFT_CONTROL);
    assert_eq!(edit.selection(), Some((6, 11)));
    assert!(edit.type_char('x'));
    assert_eq!(edit.text(), "hello x");
    assert_eq!(edit.selection(), None);
  }

  #[test]
  fn issue_cua_left_with_a_selection_goes_to_its_start() {
    let mut edit = typed("abc");
    edit.key(Key::Left, SHIFT);
    edit.key(Key::Left, SHIFT);
    assert_eq!(edit.selection(), Some((1, 3)));
    edit.key(Key::Left, NONE);
    assert_eq!(edit.caret(), 1);
    assert_eq!(edit.selection(), None);
  }

  #[test]
  fn issue_cua_ctrl_a_selects_all_and_copy_and_cut_use_it() {
    let mut edit = typed("abc");
    assert!(edit.key(Key::A, CONTROL));
    assert_eq!(edit.copy().as_deref(), Some("abc"));
    assert_eq!(edit.cut().as_deref(), Some("abc"));
    assert_eq!(edit.text(), "");
    assert_eq!(edit.cut(), None, "nothing left to cut");
  }

  #[test]
  fn issue_cua_paste_replaces_the_selection_and_keeps_one_line() {
    let mut edit = typed("ab");
    assert!(edit.paste("cd\nef"));
    assert_eq!(edit.text(), "abcd");
    assert!(edit.paste("x\u{7}y"));
    assert_eq!(edit.text(), "abcdxy");
    assert!(!edit.paste("\n"), "nothing but a line break");
  }

  #[test]
  fn issue_cua_the_length_limit_cuts_a_paste_and_refuses_a_key() {
    let mut edit = TextEdit::new("", 3);
    assert!(edit.paste("abcdef"));
    assert_eq!(edit.text(), "abc");
    assert!(!edit.type_char('d'), "the box is full");
    assert_eq!(edit.text(), "abc");
  }

  #[test]
  fn issue_cua_ctrl_backspace_and_ctrl_delete_remove_a_word() {
    let mut edit = typed("foo bar");
    edit.key(Key::Backspace, CONTROL);
    assert_eq!(edit.text(), "foo ");
    edit.key(Key::Home, NONE);
    edit.key(Key::Delete, CONTROL);
    assert_eq!(edit.text(), " ");
  }

  #[test]
  fn issue_cua_undo_and_redo_take_back_typed_runs_and_edits() {
    let mut edit = typed("abc");
    assert!(edit.key(Key::Z, CONTROL));
    assert_eq!(edit.text(), "", "the typed run is one step");
    assert!(edit.key(Key::Y, CONTROL));
    assert_eq!(edit.text(), "abc");
    edit.key(Key::Backspace, NONE);
    assert_eq!(edit.text(), "ab");
    edit.key(Key::Z, CONTROL);
    assert_eq!(edit.text(), "abc");
    assert!(edit.key(Key::Z, SHIFT_CONTROL), "Ctrl+Shift+Z redoes");
    assert_eq!(edit.text(), "ab");
  }

  #[test]
  fn issue_cua_a_new_edit_clears_the_redo_history() {
    let mut edit = typed("ab");
    edit.key(Key::Z, CONTROL);
    assert_eq!(edit.text(), "");
    assert!(edit.type_char('c'));
    edit.key(Key::Y, CONTROL);
    assert_eq!(edit.text(), "c", "nothing to redo after the new edit");
  }

  #[test]
  fn issue_cua_other_keys_are_not_handled_here() {
    let mut edit = typed("ab");
    assert!(!edit.key(Key::C, CONTROL), "copy is the game's key");
    assert!(!edit.key(Key::V, CONTROL), "paste is the game's key");
    assert!(!edit.key(Key::Enter, NONE));
    assert_eq!(edit.text(), "ab");
  }

  #[test]
  fn issue_cua_set_text_puts_the_caret_at_the_end_and_clears_undo() {
    let mut edit = typed("ab");
    edit.set_text("hello");
    assert_eq!(edit.caret(), 5);
    edit.key(Key::Z, CONTROL);
    assert_eq!(edit.text(), "hello", "undo does not reach before set_text");
  }
}
