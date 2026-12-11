//! app --- The playground's state: one buffer, two editors, and a host's
//! decisions about style, help and the keys a terminal owns.
//!
//! This crate is a host, not an editor. `pearl-vim` and `pearl-emacs` decide
//! what a key means; this module feeds them that key and keeps the state a
//! screen needs to draw -- which style is live, whether the help page is up,
//! and what the last host-owned command was. The terminal itself is in
//! `main`; everything here can be driven by a story without one.

use pearl_emacs::Emacs;
use pearl_text::{Buffer, Command, Key, Outcome};
use pearl_vim::{Mode, Vim};

/// The sample draft a person starts with: enough words and lines for a
/// motion, a word, a paragraph and a search to be worth trying.
pub const SAMPLE: &str = "\
pearl-keys-playground
An editor is a set of keys and the shape of a hand.
Move with w and b, change with c and d, repeat with a dot.
In emacs, C-f and M-f walk, C-k takes the rest of a line.
Try /shape then n, or C-s shape in emacs.
";

/// Which editor answers the keys. Switching keeps the buffer and both
/// editors' own state: a macro recorded in one style stays there.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Style {
    Vim,
    Emacs,
}

/// The whole playground. No terminal lives here.
pub struct App {
    buffer: Buffer,
    vim: Vim,
    emacs: Emacs,
    style: Style,
    help: bool,
    notice: Option<String>,
}

impl App {
    /// A fresh playground: vim first, since its modes make the difference
    /// between a key and a sentence easiest to see.
    pub fn new() -> Self {
        Self {
            buffer: Buffer::new(SAMPLE),
            vim: Vim::typing(),
            emacs: Emacs::new(),
            style: Style::Vim,
            help: false,
            notice: None,
        }
    }

    /// The text being edited, for the screen and for stories.
    pub fn buffer(&self) -> &Buffer {
        &self.buffer
    }

    /// Which editor is answering keys now.
    pub fn style(&self) -> Style {
        self.style
    }

    /// Whether the key list is showing.
    pub fn help(&self) -> bool {
        self.help
    }

    /// The last thing the host did, shown under the draft.
    pub fn notice(&self) -> Option<&str> {
        self.notice.as_deref()
    }

    /// The vim editor, so a screen can draw its mode and pending key.
    pub fn vim(&self) -> &Vim {
        &self.vim
    }

    /// The emacs editor, so a screen can draw its query and kill ring.
    pub fn emacs(&self) -> &Emacs {
        &self.emacs
    }

    /// Switch styles. Both editors keep their state; the caret is shared.
    pub fn toggle_style(&mut self) {
        self.style = match self.style {
            Style::Vim => Style::Emacs,
            Style::Emacs => Style::Vim,
        };
        self.notice = Some(match self.style {
            Style::Vim => String::from("vim keys"),
            Style::Emacs => String::from("emacs keys"),
        });
    }

    /// Show or hide the key list. Closing it keeps the draft as it was.
    pub fn toggle_help(&mut self) {
        self.help = !self.help;
    }

    /// Put the sample back, in the style that is live. A playground is safe
    /// to make a mess of: nothing here is saved anywhere.
    pub fn reset(&mut self) {
        self.buffer = Buffer::new(SAMPLE);
        self.vim = Vim::typing();
        self.emacs = Emacs::new();
        self.notice = Some(String::from("draft reset"));
    }

    /// The table the live editor uses. Vim changes its table with its mode;
    /// emacs has one. A host may bind more keys, but this one does not: every
    /// key a person presses here is the editor's own.
    pub fn map(&self) -> pearl_text::KeyMap {
        match self.style {
            Style::Vim => match self.vim.mode() {
                Mode::Insert => pearl_vim::insert(),
                Mode::Normal | Mode::Visual | Mode::VisualLine => pearl_vim::normal(),
                _ => pearl_vim::normal(),
            },
            Style::Emacs => pearl_emacs::map(),
        }
    }

    /// Hand one key to the live editor. A host command is only reported:
    /// there is no task to submit and no form to leave in a playground.
    pub fn press(&mut self, key: Key) -> Outcome {
        let map = self.map();
        let outcome = match self.style {
            Style::Vim => self.vim.handle(key, &mut self.buffer, &map),
            Style::Emacs => self.emacs.handle(key, &mut self.buffer, &map),
        };
        match outcome {
            Outcome::Host(command) => {
                self.notice = Some(host_note(command));
            }
            Outcome::Handled => {}
            Outcome::Ignored => {}
            _ => {}
        }
        outcome
    }

    /// A one-line description of the live editor's state. Vim names its mode
    /// and its pending key; both name a query while one is being typed.
    pub fn status(&self) -> String {
        let style = match self.style {
            Style::Vim => "vim",
            Style::Emacs => "emacs",
        };
        let editor = match self.style {
            Style::Vim => match self.vim.mode() {
                Mode::Normal => String::from("normal"),
                Mode::Insert => String::from("insert"),
                Mode::Visual => String::from("visual"),
                Mode::VisualLine => String::from("visual line"),
                _ => String::from("mode"),
            },
            Style::Emacs => String::from("emacs"),
        };
        let detail = match self.style {
            Style::Vim => self.vim.pending().map(|key| format!(" · pending {key}")),
            Style::Emacs => self
                .emacs
                .recording()
                .map(|key| format!(" · recording {key}")),
        }
        .unwrap_or_default();
        let query = match self.style {
            Style::Vim => self.vim.query(),
            Style::Emacs => self.emacs.query(),
        };
        let query = match query {
            Some(query) => match query.replacement() {
                Some(replacement) => {
                    format!(" · {} {}/{}", query.prompt(), query.text(), replacement)
                }
                None => format!(" · {} {}", query.prompt(), query.text()),
            },
            None => String::new(),
        };
        format!("{style} · {editor}{detail}{query}")
    }

    /// The keys the live editor answers, in the order a hand meets them.
    pub fn keys(&self) -> Vec<(&'static str, &'static str)> {
        match self.style {
            Style::Vim => pearl_vim::help(),
            Style::Emacs => pearl_emacs::help(),
        }
    }
}

impl Default for App {
    fn default() -> Self {
        Self::new()
    }
}

/// What a host-owned command would have done. The playground does not carry
/// it out, but saying so makes it clear the key reached an editor.
fn host_note(command: Command) -> String {
    match command {
        Command::Submit => String::from("host: submit"),
        Command::Leave => String::from("host: leave the draft"),
        Command::Cancel => String::from("host: cancel"),
        _ => String::from("host command"),
    }
}
