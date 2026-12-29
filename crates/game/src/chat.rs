//! Chat: the chat window and the chat input line (Spec 12.7).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::collections::VecDeque;

use jiff::tz::TimeZone;
use jiff::Timestamp;

use crate::chat_line::ChatLine;
use crate::key::Key;
use crate::text_edit::{Modifiers, TextEdit};
use crate::world_info::now_ms;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Lines kept in the chat window; older lines are dropped (L5663).
const MAX_LINES: usize = 100;

/// Sent lines kept for Up and Down recall, in this session and from those
/// before. The owner asked for "a thousand or something"
/// (features/chat.md, R592), which wins over the 50 of L5657.
pub(crate) const MAX_HISTORY: usize = 1_000;

/// Characters the edit box accepts (L5655).
pub(crate) const MAX_INPUT_CHARS: usize = 256;

/// Rows the mouse wheel scrolls per notch (L5657).
pub const SCROLL_STEP: i32 = 7;

/// How the time of day of a line is written: hours and minutes, as in
/// `[14:07]` (R592).
const STAMP_FORMAT: &str = "[%H:%M]";

/// The section sign, which normal chat may not contain (L5659).
pub(crate) const SECTION_SIGN: char = '\u{a7}';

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
  /// The input line: its text, caret, and selection (CUA; issue cua).
  edit: TextEdit,
  /// Sent lines, oldest first, each once, at most MAX_HISTORY.
  history: VecDeque<String>,
  /// The recalled entry, counted back from the newest, if recalling.
  browse: Option<usize>,
  /// The input line as it was before history recall began.
  draft: String,
  /// The highlighted suggestion, if one is highlighted.
  highlight: Option<usize>,
  /// Rows scrolled back from the newest row, as they are drawn (R592).
  scroll: usize,
  /// The time zone that the time of day of a line is told in (R592).
  zone: TimeZone,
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
  /// An empty chat with no lines, no input, and no history. It tells the
  /// time in UTC until it is given a zone.
  pub fn new() -> Chat {
    Chat {
      lines: VecDeque::new(),
      edit: TextEdit::new("", MAX_INPUT_CHARS),
      history: VecDeque::new(),
      browse: None,
      draft: String::new(),
      highlight: None,
      scroll: 0,
      zone: TimeZone::UTC,
    }
  }

  /// Tells the time of the lines from now on in `zone` (R592).
  pub(crate) fn set_zone(&mut self, zone: TimeZone) {
    self.zone = zone;
  }

  /// Takes `sent`, the lines of earlier sessions, the oldest first, for Up
  /// and Down. They come before what was sent in this one (R592).
  pub(crate) fn remember(&mut self, sent: Vec<String>) {
    let now = std::mem::take(&mut self.history);
    for line in sent.into_iter().chain(now) {
      self.push_history(line);
    }
  }

  /// The lines that Up and Down reach, the oldest first.
  pub(crate) fn sent(&self) -> &VecDeque<String> {
    &self.history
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
    let chars = prefill.chars().count();
    assert!(
      chars <= MAX_INPUT_CHARS,
      "prefill of {chars} characters exceeds the edit box"
    );
    self.edit = TextEdit::new(prefill, MAX_INPUT_CHARS);
    self.browse = None;
    self.highlight = None;
    self.scroll = 0;
  }

  /// Closes the input line and discards the unsent text (L5656).
  pub fn close(&mut self) {
    self.edit.set_text("");
    self.browse = None;
    self.draft.clear();
    self.highlight = None;
  }

  /// Inserts a typed character over the selection, at the caret.
  ///
  /// Returns false, and inserts nothing, when the box holds 256
  /// characters or when the character is a control character or the
  /// section sign (L5655, L5659).
  pub fn insert_char(&mut self, c: char) -> bool {
    if c == SECTION_SIGN {
      return false;
    }
    let typed = self.edit.type_char(c);
    if typed {
      self.edited();
    }
    typed
  }

  /// Applies an editing, navigation, or completion key to the input, with
  /// the modifiers held.
  ///
  /// `suggestions` are the valid continuations of the current input,
  /// computed by the caller (L5658). Up and Down move the highlight
  /// through them, or recall sent lines when there are none. Up on a bare
  /// slash recalls too, so "/" and then Up gives the last command as T
  /// and then Up does (R552; APPROX, the spec says only both). While no
  /// line has been sent there is nothing to recall, and Up on the bare
  /// slash moves the highlight as L5658 has it (R564). Tab moves
  /// the highlight forward and accepts that suggestion. The editing keys
  /// of `TextEdit` (the arrows, Home and End with Shift and Control,
  /// Backspace and Delete, Ctrl+A, Ctrl+Z, and redo) act on the input.
  /// Copy, cut and paste are the game's, and other keys do nothing.
  pub fn key_with(
    &mut self,
    key: Key,
    mods: Modifiers,
    suggestions: &[String],
  ) {
    match key {
      Key::Up => {
        let bare = self.edit.text() == "/"
          && self.highlight.is_none()
          && !self.history.is_empty();
        if suggestions.is_empty() || bare {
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
      _ => {
        let before = self.edit.text().to_string();
        if self.edit.key(key, mods) && self.edit.text() != before {
          self.edited();
        }
      }
    }
  }

  /// The selected characters of the input, as a start and an end.
  pub fn selection(&self) -> Option<(usize, usize)> {
    self.edit.selection()
  }

  /// The selected input, or `None` when nothing is selected (CUA copy).
  pub fn copy(&self) -> Option<String> {
    self.edit.copy()
  }

  /// Cuts the selected input and returns it, or `None` when nothing is
  /// selected (CUA cut).
  pub fn cut(&mut self) -> Option<String> {
    let text = self.edit.cut();
    if text.is_some() {
      self.edited();
    }
    text
  }

  /// Pastes the first line of `text` over the selection. The section sign
  /// is left out, as it is when typed (L5659). Returns false when nothing
  /// was pasted.
  pub fn paste(&mut self, text: &str) -> bool {
    let clean: String =
      text.chars().filter(|c| *c != SECTION_SIGN).collect();
    let pasted = self.edit.paste(&clean);
    if pasted {
      self.edited();
    }
    pasted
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

  /// Adds a line to the window, dropping the oldest past 100 (L5663). It
  /// begins with the time of day of now (R592).
  ///
  /// # Panics
  ///
  /// When the computer's clock stands before 1970.
  pub fn push_line(&mut self, text: String, system: bool) {
    let now = i64::try_from(now_ms() / 1_000)
      .expect("the time in seconds fits an i64");
    self.push_line_at(now, text, system);
  }

  /// Adds a line that came at the Unix time `at`, in seconds.
  ///
  /// # Panics
  ///
  /// When `at` lies past the end of the calendar.
  fn push_line_at(&mut self, at: i64, text: String, system: bool) {
    let stamp = Timestamp::from_second(at)
      .expect("a moment of the calendar")
      .to_zoned_datetime(self.zone.clone())
      .strftime(STAMP_FORMAT)
      .to_string();
    self.lines.push_back(ChatLine::new(stamp, text, system));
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

  /// Scrolls the window by `rows`; positive values show older ones. All
  /// the lines take `drawn` rows, as wide as they are drawn now (R592).
  ///
  /// The offset stays between the newest row and the oldest. The
  /// mouse wheel passes SCROLL_STEP per notch (L5657).
  pub fn scroll_by(&mut self, rows: i32, drawn: usize) {
    let max = i64::try_from(drawn.saturating_sub(1))
      .expect("row count fits in i64");
    let current =
      i64::try_from(self.scroll).expect("scroll offset fits in i64");
    let moved = (current + i64::from(rows)).clamp(0, max);
    self.scroll =
      usize::try_from(moved).expect("clamped scroll offset is not negative");
  }

  /// The rows that the open chat is scrolled back from the newest one.
  pub fn scrolled(&self) -> usize {
    self.scroll
  }

  /// The newest `count` lines, oldest first, whatever the scroll offset:
  /// the chat that is not open shows only the last few (L5663; R564).
  pub fn newest(&self, count: usize) -> Vec<&ChatLine> {
    let start = self.lines.len().saturating_sub(count);
    self.lines.range(start..).collect()
  }

  /// The input line as text.
  pub fn input(&self) -> String {
    self.edit.text().to_string()
  }

  /// The cursor position in characters, from 0 to the input length.
  pub fn cursor(&self) -> usize {
    self.edit.caret()
  }

  /// The highlight, when it names one of `count` suggestions. After Tab
  /// accepts a command, the input ends in a space, so no suggestion is
  /// left and the kept index names none (issue chat_tab_crash).
  pub fn highlight_in(&self, count: usize) -> Option<usize> {
    self.highlight.filter(|&index| index < count)
  }

  /// Highlights no suggestion any more: the next Tab or Down takes the
  /// first one (R590).
  pub fn forget_highlight(&mut self) {
    self.highlight = None;
  }

  /// Whether the input is a line recalled with Up or Down and not edited
  /// since (R552).
  pub fn browsing(&self) -> bool {
    self.browse.is_some()
  }

  /// The input without surrounding whitespace.
  fn trimmed(&self) -> String {
    self.edit.text().trim().to_string()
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

  /// Appends a sent line to the history, after dropping any earlier copy
  /// of it, so each line is kept once at its newest use (issue
  /// chat_history). Drops the oldest past `MAX_HISTORY`.
  fn push_history(&mut self, line: String) {
    self.history.retain(|entry| *entry != line);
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
    self.edit.set_text(text);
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
        self.draft = self.edit.text().to_string();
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
        let draft = self.draft.clone();
        self.set_input(&draft);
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

  impl Chat {
    /// A key with no modifier held, for the tests (see `key_with`).
    fn key(&mut self, key: Key, suggestions: &[String]) {
      self.key_with(key, Modifiers::NONE, suggestions);
    }

    /// The highlighted suggestion index, if one is highlighted. The game
    /// reads the highlight through `highlight_in`, so only tests need it.
    fn highlight(&self) -> Option<usize> {
      self.highlight
    }
  }

  /// Types `text` into an open chat, one character at a time.
  fn type_text(chat: &mut Chat, text: &str) {
    for c in text.chars() {
      assert!(chat.insert_char(c), "character {c:?} was refused");
    }
  }

  /// Sends `text` the way Enter does: a command when it starts with a
  /// slash, and a chat message otherwise (L5655).
  fn send(chat: &mut Chat, text: &str) {
    chat.open("");
    type_text(chat, text);
    let sent = chat.submit_command().or_else(|| chat.submit_message());
    assert!(sent.is_some(), "{text:?} was not sent");
  }

  /// Presses Up `count` times and returns the input after each press.
  fn up_presses(chat: &mut Chat, count: usize) -> Vec<String> {
    (0..count)
      .map(|_| {
        chat.key(Key::Up, &[]);
        chat.input()
      })
      .collect()
  }

  /// The strings of `items` as owned lines.
  fn owned(items: &[&str]) -> Vec<String> {
    items.iter().map(|s| s.to_string()).collect()
  }

  #[test]
  fn spec_12_7_2_window_keeps_the_newest_100_lines() {
    let mut chat = Chat::new();
    for i in 0..105 {
      chat.push_line(i.to_string(), false);
    }
    let shown = chat.newest(200);
    assert_eq!(shown.len(), 100);
    assert_eq!(shown[0].wrap(320), vec!["5".to_string()]);
    assert_eq!(shown[99].wrap(320), vec!["104".to_string()]);
  }

  #[test]
  fn r592_history_keeps_the_newest_1000_sent_lines() {
    let mut chat = Chat::new();
    for i in 0..1_010 {
      chat.open("");
      type_text(&mut chat, &format!("m{i}"));
      assert_eq!(chat.submit_message(), Some(format!("m{i}")));
    }
    let history: Vec<String> = chat.history.iter().cloned().collect();
    assert_eq!(history.len(), 1_000);
    assert_eq!(history[0], "m10");
    assert_eq!(history[999], "m1009");
  }

  #[test]
  fn issue_chat_history_a_command_sent_twice_is_kept_once() {
    let mut chat = Chat::new();
    send(&mut chat, "/tp 1 2 3");
    send(&mut chat, "/tp 1 2 3");
    let history: Vec<String> = chat.history.iter().cloned().collect();
    assert_eq!(history, owned(&["/tp 1 2 3"]));
    assert_eq!(
      up_presses(&mut chat, 2),
      owned(&["/tp 1 2 3", "/tp 1 2 3"])
    );
  }

  #[test]
  fn issue_chat_history_a_command_sent_three_times_is_kept_once() {
    let mut chat = Chat::new();
    for _ in 0..3 {
      send(&mut chat, "/time set day");
    }
    let history: Vec<String> = chat.history.iter().cloned().collect();
    assert_eq!(history, owned(&["/time set day"]));
    assert_eq!(
      up_presses(&mut chat, 2),
      owned(&["/time set day", "/time set day"])
    );
  }

  #[test]
  fn issue_chat_history_recall_follows_the_order_of_last_use() {
    let mut chat = Chat::new();
    // Sent oldest first: /a, /b, /a, hi, /b, /a, hi. The last uses are
    // /b (5th), /a (6th), and hi (7th), so the history is /b, /a, hi.
    for text in ["/a", "/b", "/a", "hi", "/b", "/a", "hi"] {
      send(&mut chat, text);
    }
    let history: Vec<String> = chat.history.iter().cloned().collect();
    assert_eq!(history, owned(&["/b", "/a", "hi"]));
    assert_eq!(
      up_presses(&mut chat, 4),
      owned(&["hi", "/a", "/b", "/b"])
    );
  }

  #[test]
  fn issue_chat_history_a_repeat_still_keeps_the_newest_1000() {
    let mut chat = Chat::new();
    for i in 0..1_000 {
      send(&mut chat, &format!("m{i}"));
    }
    send(&mut chat, "m0");
    let history: Vec<String> = chat.history.iter().cloned().collect();
    assert_eq!(history.len(), 1_000);
    assert_eq!(history[0], "m1");
    assert_eq!(history[999], "m0");
  }

  #[test]
  fn r592_up_reaches_what_was_sent_in_earlier_sessions() {
    let mut chat = Chat::new();
    send(&mut chat, "/seed");
    // The file of the sessions before comes in, with one line that was
    // sent again since.
    chat.remember(owned(&["/time set day", "/seed", "hello"]));
    assert_eq!(chat.sent(), &owned(&["/time set day", "hello", "/seed"]));
    chat.open("");
    assert_eq!(
      up_presses(&mut chat, 4),
      owned(&["/seed", "hello", "/time set day", "/time set day"])
    );
  }

  #[test]
  fn r592_a_line_keeps_the_time_of_day_at_which_it_came() {
    let mut chat = Chat::new();
    // 14:07:30 on 1 January 1970, in UTC.
    let at = 14 * 3_600 + 7 * 60 + 30;
    chat.push_line_at(at, "hi".to_string(), false);
    chat.push_line_at(at + 60, "<b> 2".to_string(), true);
    // A zone an hour before UTC, and two in summer, holds for the lines
    // that come under it. Day 181 of 1970 is 1 July.
    let rule = "CET-1CEST,M3.5.0,M10.5.0/3";
    chat.set_zone(TimeZone::posix(rule).expect("a time zone rule"));
    chat.push_line_at(at, "3".to_string(), false);
    chat.push_line_at(at + 181 * 86_400, "4".to_string(), false);
    chat.tick();
    let stamps = |chat: &Chat| -> Vec<String> {
      chat.newest(9).iter().map(|l| l.stamp().to_string()).collect()
    };
    let told = owned(&["[14:07]", "[14:08]", "[15:07]", "[16:07]"]);
    assert_eq!(stamps(&chat), told);
    // The line of now has a time too, of the same form.
    chat.push_line("now".to_string(), true);
    let now = stamps(&chat)[4].clone();
    assert_eq!(now.len(), "[14:07]".len(), "{now}");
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
  fn issue_chat_tab_crash_accepted_command_names_no_suggestion() {
    // Tab accepts "/time " (the game's suggestions end in a space), which
    // leaves no suggestion. The kept index must name none, or the chat
    // screen asserts when it is drawn.
    let mut chat = Chat::new();
    chat.open("/");
    let suggestions = vec!["/time ".to_string()];
    chat.key(Key::Tab, &suggestions);
    assert_eq!(chat.input(), "/time ");
    assert_eq!(chat.highlight(), Some(0), "the index is kept");
    assert_eq!(chat.highlight_in(0), None, "no suggestion is left");
    assert_eq!(chat.highlight_in(1), Some(0), "a suggestion still is");
  }

  #[test]
  fn r552_up_on_a_bare_slash_recalls_and_down_opens_the_popup() {
    let names = vec!["/time ".to_string(), "/tp ".to_string()];
    let mut chat = Chat::new();
    send(&mut chat, "/seed");
    chat.open("/");
    chat.key(Key::Up, &names);
    assert_eq!(chat.input(), "/seed");
    assert!(chat.browsing());
    chat.key(Key::Down, &[]);
    assert_eq!(chat.input(), "/", "the draft comes back");
    assert!(!chat.browsing());
    chat.key(Key::Down, &names);
    assert_eq!(chat.highlight(), Some(0));
    chat.key(Key::Down, &names);
    chat.key(Key::Up, &names);
    assert_eq!(chat.highlight(), Some(0), "now Up moves the highlight");
    assert_eq!(chat.input(), "/");
  }

  #[test]
  fn r564_up_on_a_bare_slash_moves_the_highlight_with_no_history() {
    // No line has been sent, so there is nothing to recall: Up enters
    // the popup from its end (L5658). It did nothing at all.
    let names = vec!["/time ".to_string(), "/tp ".to_string()];
    let mut chat = Chat::new();
    chat.open("/");
    chat.key(Key::Up, &names);
    assert_eq!(chat.highlight(), Some(1), "the last suggestion");
    assert_eq!(chat.input(), "/");
    assert!(!chat.browsing());
    chat.key(Key::Up, &names);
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
  fn issue_cua_chat_selects_copies_cuts_and_pastes_the_input() {
    let mut chat = Chat::new();
    chat.open("hello world");
    chat.key_with(Key::Left, Modifiers::new(true, true), &[]);
    assert_eq!(chat.selection(), Some((6, 11)));
    assert_eq!(chat.copy().as_deref(), Some("world"));
    assert_eq!(chat.cut().as_deref(), Some("world"));
    assert_eq!(chat.input(), "hello ");
    assert!(chat.paste("there\nagain"));
    assert_eq!(chat.input(), "hello there");
  }

  #[test]
  fn issue_cua_chat_paste_leaves_out_the_section_sign() {
    let mut chat = Chat::new();
    chat.open("");
    assert!(chat.paste("a\u{a7}b"));
    assert_eq!(chat.input(), "ab");
  }

  #[test]
  fn issue_cua_chat_undo_takes_back_an_edit() {
    let mut chat = Chat::new();
    chat.open("");
    type_text(&mut chat, "abc");
    chat.key_with(Key::Z, Modifiers::new(false, true), &[]);
    assert_eq!(chat.input(), "");
  }

  #[test]
  fn spec_12_7_2_scroll_stays_between_newest_and_oldest() {
    let mut chat = Chat::new();
    for i in 0..3 {
      chat.push_line(format!("line{i}"), false);
    }
    chat.scroll_by(SCROLL_STEP, 3);
    assert_eq!(chat.scrolled(), 2);
    chat.scroll_by(-SCROLL_STEP, 3);
    assert_eq!(chat.scrolled(), 0);
    // A chat that is cleared or empty has nowhere to scroll to.
    chat.scroll_by(SCROLL_STEP, 0);
    assert_eq!(chat.scrolled(), 0);
  }

  #[test]
  fn r564_the_newest_lines_do_not_follow_the_scroll() {
    let mut chat = Chat::new();
    for i in 0..10 {
      chat.push_line(format!("line{i}"), false);
    }
    chat.open("");
    chat.scroll_by(SCROLL_STEP, 10);
    // The offset outlives the open chat, and a line arrives after it.
    chat.close();
    chat.push_line("new".to_string(), true);
    assert_eq!(chat.scrolled(), 7);
    let latest = chat.newest(7);
    assert_eq!(latest.len(), 7);
    assert_eq!(latest[0].wrap(320), vec!["line4".to_string()]);
    assert_eq!(latest[6].wrap(320), vec!["new".to_string()]);
    assert_eq!(chat.newest(200).len(), 11, "no more than there are");
  }

  #[test]
  fn spec_12_7_2_clear_lines_empties_the_window() {
    let mut chat = Chat::new();
    chat.push_line("hi".to_string(), true);
    chat.clear_lines();
    assert!(chat.newest(10).is_empty());
  }
}
