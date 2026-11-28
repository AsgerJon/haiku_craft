//! CommandOutput: feedback lines of a command.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The feedback lines of one command, shown in chat (Spec 12.7.2).
///
/// A command with nothing to report has no lines.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CommandOutput {
  /// The lines, in the order they show.
  pub lines: Vec<String>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl CommandOutput {
  /// Output holding the single line `text`.
  pub fn line(text: String) -> CommandOutput {
    CommandOutput { lines: vec![text] }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::CommandOutput;

  #[test]
  fn default_output_has_no_lines() {
    assert!(CommandOutput::default().lines.is_empty());
  }

  #[test]
  fn line_holds_one_line() {
    let out = CommandOutput::line("Seed: 7".to_string());
    assert_eq!(out.lines, vec!["Seed: 7".to_string()]);
  }
}
