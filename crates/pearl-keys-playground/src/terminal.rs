//! terminal --- Ask the terminal what it is before the first key is read.
//!
//! The probe, its pure reply parsers and the terminal lease live in
//! `pearl-terminal`, shared with pearl-agent's surface. This module is the
//! playground's own name for them.

pub use pearl_terminal::probe::{parse_keyboard_flags, parse_name, probe};
pub use pearl_terminal::{Encoding, Terminal};
