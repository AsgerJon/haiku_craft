//! Black-box spec checks for section 12.10.1 (default bindings) of
//! cleanroom-game-description.md.
//!
//! Every row of the bindings table is a key or mouse binding inside
//! the windowed game. The haiku_craft binary exposes only the command
//! line modes --help, --headless, --screenshot and --gen-bench. None
//! of them reports or dispatches a key binding, so no rule in 12.10.1
//! has a behaviour that a test can reach through the binary. No test
//! is defined here until the game offers an observable surface for
//! these bindings.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

// No 12.10.1 binding is reachable through the binary, so those rules are
// covered by the key map unit tests.
