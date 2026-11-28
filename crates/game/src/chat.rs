//! Chat: the chat window and the chat input line (Spec 12.7).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::collections::VecDeque;

use crate::chat_line::ChatLine;
use crate::key::Key;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Lines kept in the chat window; older lines are dropped (L5663).
const MAX_LINES: usize = 100;

/// Sent lines kept for Up and Down recall (L5657).
const MAX_HISTORY: usize = 50;

/// Characters the edit box accepts (L5655).
const MAX_INPUT_CHARS: usize = 256;

/// Lines the mouse wheel scrolls per notch (L5657).
pub const SCROLL_STEP: i32 = 7;

/// The section sign, which normal chat may not contain (L5659).
const SECTION_SIGN: char = '\u{a7}';

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The chat window and the chat input line (Spec 12.7).
///
/// Enter and Escape are not keys of this type: the game sends with
/// `submit_command` or `submit_message`, and closes with `close`.
#[derive(Clone, Debug, PartialEq)]
pub struct Chat {
  /// Chat lines, oldest first, at most MAX_LINES.
  lines: VecDeque<ChatLine>,
  /// The input line, one entry per character.
  input: Vec<char>,
  /// The edit position in `input`, from 0 to its length.
  cursor: usize,
  /// Sent lines, oldest first, at most MAX_HISTORY.
  history: VecDeque<String>,
  /// The recalled entry, counted back from the newest, if recalling.
  browse: Option<usize>,
  /// The input line as it was before history recall began.
  draft: Vec<char>,
  /// The highlighted suggestion, if one is highlighted.
  highlight: Option<usize>,
  /// Lines scrolled back from the newest line.
  scroll: usize,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Default for Chat {
  fn default() -> Chat {
    Chat::new()
  }
}

impl Chat {
  /// An empty chat with no lines, no input, and no history.
  pub fn new() -> Chat {
    Chat {
      lines: VecDeque::new(),
      input: Vec::new(),
      cursor: 0,
      history: VecDeque::new(),
      browse: None,
      draft: Vec::new(),
      highlight: None,
      scroll: 0,
    }
  }

  /// Opens the input line with `prefill` typed in, cursor at the end.
  ///
  /// Pass "" for T (Open Chat) and "/" for / (Open Command) (L5654).
  /// The window scrolls back to the newest line.
  ///
  /// # Panics
  ///
  /// When `prefill` holds more than 256 characters.
  pub fn open(&mut self, prefill: &str) {
    let chars: Vec<char> = prefill.chars().collect();
    assert!(
      chars.len() <= MAX_INPUT_CHARS,
      "prefill of {} characters exceeds the edit box",
      chars.len()
    );
    self.input = chars;
    self.cursor = self.input.len();
    self.browse = None;
    self.highlight = None;
    self.scroll = 0;
  }

  /// Closes the input line and discards the unsent text (L5656).
  pub fn close(&mut self) {
    self.input.clear();
    self.cursor = 0;
    self.browse = None;
    self.draft.clear();
    self.highlight = None;
  }

  /// Inserts a typed character at the cursor.
  ///
  /// Returns false, and inserts nothing, when the box holds 256
  /// characters or when the character is a control character or the
  /// section sign (L5655, L5659).
  pub fn insert_char(&mut self, c: char) -> bool {
    if self.input.len() >= MAX_INPUT_CHARS
      || c.is_control()
      || c == SECTION_SIGN
    {
      return false;
    }
    self.input.insert(self.cursor, c);
    self.cursor += 1;
    self.edited();
    true
  }

  /// Applies an editing, navigation, or completion key to the input.
  ///
  /// `suggestions` are the valid continuations of the current input,
  /// computed by the caller (L5658). Up and Down move the highlight
  /// through them, or recall sent lines when there are none. Tab moves
  /// the highlight forward and accepts that suggestion. Backspace,
  /// Delete, the arrow keys, Home, and End edit or move the cursor.
  /// Other keys do nothing.
  pub fn key(&mut self, key: Key, suggestions: &[String]) {
    match key {
      Key::Backspace => {
        if self.cursor > 0 {
          self.cursor -= 1;
          self.input.remove(self.cursor);
          self.edited();
        }
      }
      Key::Delete => {
        if self.cursor < self.input.len() {
          self.input.remove(self.cursor);
          self.edited();
        }
      }
      Key::Left => self.cursor = self.cursor.saturating_sub(1),
      Key::Right => self.cursor = (self.cursor + 1).min(self.input.len()),
      Key::Home => self.cursor = 0,
      Key::End => self.cursor = self.input.len(),
      Key::Up => {
        if suggestions.is_empty() {
          self.recall_older();
        } else {
          self.step_highlight(suggestions.len(), false);
        }
      }
      Key::Down => {
        if suggestions.is_empty() {
          self.recall_newer();
        } else {
          self.step_highlight(suggestions.len(), true);
        }
      }
      Key::Tab if !suggestions.is_empty() => {
        let index = self.step_highlight(suggestions.len(), true);
        self.set_input(&suggestions[index]);
      }
      _ => {}
    }
  }

  /// Sends the input as a command when it starts with a slash (L5655).
  ///
  /// Returns the text after the slash, which may be empty, and records
  /// the whole line in the history. Returns None, leaving the input as
  /// it is, when the input is blank or is a plain message.
  pub fn submit_command(&mut self) -> Option<String> {
    if !self.trimmed().starts_with('/') {
      return None;
    }
    let line = self.take_line()?;
    let rest = line
      .strip_prefix('/')
      .expect("the trimmed line starts with a slash");
    Some(rest.to_string())
  }

  /// Sends the input as a chat message unless it is a command (L5655).
  ///
  /// Returns the trimmed text and records it in the history. Returns
  /// None, leaving the input as it is, when the input is blank or
  /// starts with a slash.
  pub fn submit_message(&mut self) -> Option<String> {
    if self.trimmed().starts_with('/') {
      return None;
    }
    self.take_line()
  }

  /// Adds a line to the window, dropping the oldest past 100 (L5663).
  pub fn push_line(&mut self, text: String, system: bool) {
    self.lines.push_back(ChatLine::new(text, system));
    while self.lines.len() > MAX_LINES {
      self.lines.pop_front();
    }
  }

  /// Removes every line from the window (F3 with D, L5879).
  pub fn clear_lines(&mut self) {
    self.lines.clear();
    self.scroll = 0;
  }

  /// Ages every line by one tick. Call once per game tick.
  pub fn tick(&mut self) {
    for line in &mut self.lines {
      line.tick();
    }
  }

  /// Scrolls the window by `lines`; positive values show older lines.
  ///
  /// The offset stays between the newest line and the oldest. The
  /// mouse wheel passes SCROLL_STEP per notch (L5657).
  pub fn scroll_by(&mut self, lines: i32) {
    let max = i64::try_from(self.lines.len().saturating_sub(1))
      .expect("line count fits in i64");
    let current =
      i64::try_from(self.scroll).expect("scroll offset fits in i64");
    let moved = (current + i64::from(lines)).clamp(0, max);
    self.scroll =
      usize::try_from(moved).expect("clamped scroll offset is not negative");
  }

  /// The newest `count` lines above the scroll offset, oldest first.
  pub fn window(&self, count: usize) -> Vec<&ChatLine> {
    let end = self.lines.len().saturating_sub(self.scroll);
    let start = end.saturating_sub(count);
    self.lines.range(start..end).collect()
  }

  /// The input line as text.
  pub fn input(&self) -> String {
    self.input.iter().collect()
  }

  /// The cursor position in characters, from 0 to the input length.
  pub fn cursor(&self) -> usize {
    self.cursor
  }

  /// The highlighted suggestion index, if one is highlighted.
  pub fn highlight(&self) -> Option<usize> {
    self.highlight
  }

  /// The input without surrounding whitespace.
  fn trimmed(&self) -> String {
    self.input.iter().collect::<String>().trim().to_string()
  }

  /// Sends the trimmed input, records it, and clears the input line.
  fn take_line(&mut self) -> Option<String> {
    let text = self.trimmed();
    if text.is_empty() {
      return None;
    }
    self.push_history(text.clone());
    self.close();
    Some(text)
  }

  /// Appends a sent line to the history, dropping the oldest past 50.
  fn push_history(&mut self, line: String) {
    self.history.push_back(line);
    while self.history.len() > MAX_HISTORY {
      self.history.pop_front();
    }
  }

  /// Forgets any history recall and highlight after an edit.
  fn edited(&mut self) {
    self.browse = None;
    self.highlight = None;
  }

  /// Replaces the input with `text` and moves the cursor to its end.
  fn set_input(&mut self, text: &str) {
    self.input = text.chars().collect();
    self.cursor = self.input.len();
  }

  /// Moves the highlight among `count` suggestions and returns it.
  ///
  /// With no highlight, forward selects the first and backward the
  /// last. The count must be at least 1.
  fn step_highlight(&mut self, count: usize, forward: bool) -> usize {
    let next = match (self.highlight, forward) {
      (None, true) => 0,
      (None, false) => count - 1,
      (Some(i), true) => (i + 1) % count,
      (Some(i), false) => (i + count - 1) % count,
    };
    self.highlight = Some(next);
    next
  }

  /// Recalls the next older sent line, keeping the draft.
  fn recall_older(&mut self) {
    if self.history.is_empty() {
      return;
    }
    let next = match self.browse {
      None => {
        self.draft = self.input.clone();
        0
      }
      Some(i) => (i + 1).min(self.history.len() - 1),
    };
    self.show_history(next);
  }

  /// Recalls the next newer sent line, or the draft after the newest.
  fn recall_newer(&mut self) {
    match self.browse {
      None => {}
      Some(0) => {
        self.browse = None;
        self.input = self.draft.clone();
        self.cursor = self.input.len();
        self.highlight = None;
      }
      Some(i) => self.show_history(i - 1),
    }
  }

  /// Shows the sent line `back` steps from the newest.
  fn show_history(&mut self, back: usize) {
    let index = self.history.len() - 1 - back;
    let entry = self.history[index].clone();
    self.set_input(&entry);
    self.browse = Some(back);
    self.highlight = None;
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  /// Types `text` into an open chat, one character at a time.
  fn type_text(chat: &mut Chat, text: &str) {
    for c in text.chars() {
      assert!(chat.insert_char(c), "character {c:?} was refused");
    }
  }

  #[test]
  fn spec_12_7_2_window_keeps_the_newest_100_lines() {
    let mut chat = Chat::new();
    for i in 0..105 {
      chat.push_line(i.to_string(), false);
    }
    let shown = chat.window(200);
    assert_eq!(shown.len(), 100);
    assert_eq!(shown[0].wrap(320), vec!["5".to_string()]);
    assert_eq!(shown[99].wrap(320), vec!["104".to_string()]);
  }

  #[test]
  fn spec_12_7_1_history_keeps_the_newest_50_sent_lines() {
    let mut chat = Chat::new();
    for i in 0..60 {
      chat.open("");
      type_text(&mut chat, &format!("m{i}"));
      assert_eq!(chat.submit_message(), Some(format!("m{i}")));
    }
    let history: Vec<String> = chat.history.iter().cloned().collect();
    assert_eq!(history.len(), 50);
    assert_eq!(history[0], "m10");
    assert_eq!(history[49], "m59");
  }

  #[test]
  fn spec_12_7_1_input_stops_at_256_characters() {
    let mut chat = Chat::new();
    chat.open("");
    for _ in 0..256 {
      assert!(chat.insert_char('a'));
    }
    assert!(!chat.insert_char('a'));
    assert_eq!(chat.input().chars().count(), 256);
  }

  #[test]
  fn spec_12_7_1_slash_line_is_a_command_without_the_slash() {
    let mut chat = Chat::new();
    chat.open("/");
    type_text(&mut chat, "tp 1 2 3");
    assert_eq!(chat.submit_message(), None);
    assert_eq!(chat.input(), "/tp 1 2 3");
    assert_eq!(chat.submit_command(), Some("tp 1 2 3".to_string()));
    assert_eq!(chat.input(), "");
    assert_eq!(chat.submit_command(), None);
  }

  #[test]
  fn spec_12_7_1_bare_slash_is_an_empty_command() {
    let mut chat = Chat::new();
    chat.open("/");
    assert_eq!(chat.submit_command(), Some(String::new()));
  }

  #[test]
  fn spec_12_7_1_plain_text_is_a_message_not_a_command() {
    let mut chat = Chat::new();
    chat.open("");
    type_text(&mut chat, "  hi  ");
    assert_eq!(chat.submit_command(), None);
    assert_eq!(chat.submit_message(), Some("hi".to_string()));
    chat.open("");
    assert_eq!(chat.submit_message(), None);
  }

  #[test]
  fn spec_12_7_1_up_recalls_history_and_down_restores_the_draft() {
    let mut chat = Chat::new();
    chat.open("");
    type_text(&mut chat, "a");
    chat.submit_message();
    chat.open("/b");
    chat.submit_command();
    chat.open("");
    type_text(&mut chat, "dr");
    chat.key(Key::Up, &[]);
    assert_eq!(chat.input(), "/b");
    chat.key(Key::Up, &[]);
    assert_eq!(chat.input(), "a");
    chat.key(Key::Up, &[]);
    assert_eq!(chat.input(), "a");
    chat.key(Key::Down, &[]);
    assert_eq!(chat.input(), "/b");
    chat.key(Key::Down, &[]);
    assert_eq!(chat.input(), "dr");
  }

  #[test]
  fn spec_12_7_1_tab_cycles_and_accepts_suggestions() {
    let mut chat = Chat::new();
    chat.open("/");
    let suggestions =
      vec!["/time".to_string(), "/tp".to_string(), "/say".to_string()];
    chat.key(Key::Tab, &suggestions);
    assert_eq!(chat.input(), "/time");
    chat.key(Key::Tab, &suggestions);
    assert_eq!(chat.input(), "/tp");
    chat.key(Key::Tab, &suggestions);
    assert_eq!(chat.input(), "/say");
    chat.key(Key::Tab, &suggestions);
    assert_eq!(chat.input(), "/time");
    assert_eq!(chat.highlight(), Some(0));
  }

  #[test]
  fn spec_12_7_1_up_and_down_move_the_highlight() {
    let mut chat = Chat::new();
    chat.open("/t");
    let suggestions = vec!["/time".to_string(), "/tp".to_string()];
    chat.key(Key::Down, &suggestions);
    assert_eq!(chat.highlight(), Some(0));
    chat.key(Key::Up, &suggestions);
    assert_eq!(chat.highlight(), Some(1));
    assert_eq!(chat.input(), "/t");
  }

  #[test]
  fn spec_12_7_1_backspace_and_delete_edit_at_the_cursor() {
    let mut chat = Chat::new();
    chat.open("ab");
    chat.key(Key::Left, &[]);
    assert_eq!(chat.cursor(), 1);
    chat.key(Key::Backspace, &[]);
    assert_eq!(chat.input(), "b");
    assert_eq!(chat.cursor(), 0);
    chat.key(Key::Delete, &[]);
    assert_eq!(chat.input(), "");
    chat.key(Key::Backspace, &[]);
    assert_eq!(chat.input(), "");
  }

  #[test]
  fn spec_12_7_1_control_characters_and_section_sign_are_refused() {
    let mut chat = Chat::new();
    chat.open("");
    assert!(!chat.insert_char('\n'));
    assert!(!chat.insert_char('\u{a7}'));
    assert!(chat.insert_char('\u{e9}'));
    assert_eq!(chat.input(), "\u{e9}");
  }

  #[test]
  fn spec_12_7_2_scroll_stays_between_newest_and_oldest() {
    let mut chat = Chat::new();
    for i in 0..3 {
      chat.push_line(format!("line{i}"), false);
    }
    chat.scroll_by(SCROLL_STEP);
    assert_eq!(chat.scroll, 2);
    assert_eq!(chat.window(2)[0].wrap(320), vec!["line0".to_string()]);
    chat.scroll_by(-SCROLL_STEP);
    assert_eq!(chat.scroll, 0);
    assert_eq!(chat.window(2)[1].wrap(320), vec!["line2".to_string()]);
  }

  #[test]
  fn spec_12_7_2_clear_lines_empties_the_window() {
    let mut chat = Chat::new();
    chat.push_line("hi".to_string(), true);
    chat.clear_lines();
    assert!(chat.window(10).is_empty());
  }
}
