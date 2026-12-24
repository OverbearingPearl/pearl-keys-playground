//! terminal --- Ask the terminal what it is before the first key is read.
//!
//! The probe, its pure reply parsers and the terminal lease live in
//! `pearl-terminal`, shared with pearl-agent's surface. This module is the
//! playground's own name for them.

use std::env;

pub use pearl_terminal::probe::{parse_keyboard_flags, parse_name, probe};
pub use pearl_terminal::{Encoding, Platform, Support, Terminal, notice, platform, suggest};

/// The terminal named by `$TERM_PROGRAM`, for stories that want a name
/// before the host loop has probed.
///
/// `pearl_tui::run` now probes first and calls `Host::terminal`, so the live
/// playground reads the real probe result. This environment fallback stays
/// for the stories that build an `App` without a terminal.
pub fn named(term_program: Option<&str>) -> Terminal {
    let lower = term_program.map(str::to_ascii_lowercase);
    let name = match lower.as_deref() {
        Some(value) if value.contains("ghostty") => String::from("Ghostty"),
        Some(value) if value.contains("apple_terminal") || value.contains("terminal.app") => {
            String::from("Terminal.app")
        }
        Some(value) if value.contains("wezterm") => String::from("WezTerm"),
        Some(value) if value.contains("iterm") => String::from("iTerm2"),
        Some(value) if value.contains("kitty") => String::from("kitty"),
        Some(_) => term_program.unwrap_or_default().to_string(),
        None => String::from("unknown terminal"),
    };
    Terminal::new(name, Encoding::Plain)
}

/// The same, read from the environment the process was started in.
pub fn named_from_env() -> Terminal {
    named(env::var("TERM_PROGRAM").ok().as_deref())
}
