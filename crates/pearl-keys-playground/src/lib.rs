//! pearl-keys-playground --- A terminal to try pearl's vim and emacs keys.
//!
//! The binary draws this library's state. The pieces are public so a story
//! can press a key without opening a terminal: `app` holds the two editors
//! and the host's decisions, `keys` translates terminal events, and `view`
//! makes the caret visible in the buffer's lines.

pub mod app;
pub mod keys;
pub mod view;
