//! pearl-keys-playground --- A terminal to try pearl's plain, vim and emacs
//! keys.
//!
//! The binary draws this library's state. The pieces are public so a story
//! can press a key without opening a terminal: `app` holds the three
//! styles and the host's decisions, `keys` translates terminal events,
//! `terminal` asks the terminal what it can send, and `view` makes the caret
//! visible in the buffer's lines.

pub mod app;
pub mod cli;
pub mod keys;
pub mod terminal;
pub mod view;
