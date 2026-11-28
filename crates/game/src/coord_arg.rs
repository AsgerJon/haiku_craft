//! CoordArg: an absolute or relative coordinate in a command.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::command_error::CommandError;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The prefix that makes a coordinate relative to the sender.
///
/// Spec 9.13 names coordinates for teleport (L4314) but gives no
/// syntax, so this prefix is our own choice (R113).
const RELATIVE_PREFIX: char = '~';

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One coordinate argument of a command (Spec 9.13.2, L4314).
///
/// `Absolute` is a fixed value, such as `64` or `-12.5`. `Relative` is
/// an offset from the sender's coordinate, written `~` alone (offset 0)
/// or `~` followed by a number.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum CoordArg {
  /// A fixed coordinate.
  Absolute(f64),
  /// An offset from the sender's coordinate.
  Relative(f64),
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl CoordArg {
  /// Reads one coordinate argument from its command text.
  ///
  /// The text is a finite number, or `~` with an optional finite number.
  /// `usage` is the command's usage line, reported when the text is
  /// neither form.
  ///
  /// # Errors
  ///
  /// `CommandError::Syntax` carrying `usage` when `text` is not one of
  /// those forms (for example `nan`, `inf`, `^1`, or an empty string).
  pub fn parse(
    text: &str,
    usage: &'static str,
  ) -> Result<CoordArg, CommandError> {
    let syntax = CommandError::Syntax { usage };
    match text.strip_prefix(RELATIVE_PREFIX) {
      Some("") => Ok(CoordArg::Relative(0.0)),
      Some(rest) => finite(rest).map(CoordArg::Relative).ok_or(syntax),
      None => finite(text).map(CoordArg::Absolute).ok_or(syntax),
    }
  }

  /// The coordinate this argument names, given the sender's `origin`.
  ///
  /// An absolute argument is its own value; a relative one is `origin`
  /// plus its offset.
  pub fn resolve(self, origin: f64) -> f64 {
    match self {
      CoordArg::Absolute(value) => value,
      CoordArg::Relative(offset) => origin + offset,
    }
  }
}

/// The number `text` reads as, when it is finite.
fn finite(text: &str) -> Option<f64> {
  text.parse::<f64>().ok().filter(|value| value.is_finite())
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  /// A fixed usage line, since these tests check the parse, not its
  /// text. An own test fixture (R132).
  const USAGE: &str = "tp <x> <y> <z>";

  #[test]
  fn spec_9_13_2_absolute_numbers_parse() {
    let twelve = CoordArg::parse("12", USAGE).expect("12 is a number");
    assert_eq!(twelve, CoordArg::Absolute(12.0));
    let neg = CoordArg::parse("-12.5", USAGE).expect("-12.5 is a number");
    assert_eq!(neg, CoordArg::Absolute(-12.5));
  }

  #[test]
  fn tilde_forms_are_relative() {
    let here = CoordArg::parse("~", USAGE).expect("~ is relative");
    assert_eq!(here, CoordArg::Relative(0.0));
    let down = CoordArg::parse("~-1.5", USAGE).expect("~-1.5 is relative");
    assert_eq!(down, CoordArg::Relative(-1.5));
    let up = CoordArg::parse("~+2", USAGE).expect("~+2 is relative");
    assert_eq!(up, CoordArg::Relative(2.0));
  }

  #[test]
  fn malformed_text_is_a_syntax_error() {
    for text in ["", "~~", "nan", "inf", "~nan", "12a", "^1", "~ 1"] {
      assert!(CoordArg::parse(text, USAGE).is_err(), "text {text:?}");
    }
  }

  #[test]
  fn resolve_adds_relative_offsets_to_the_origin() {
    assert_eq!(CoordArg::Relative(1.5).resolve(10.0), 11.5);
    assert_eq!(CoordArg::Absolute(3.0).resolve(10.0), 3.0);
  }
}
