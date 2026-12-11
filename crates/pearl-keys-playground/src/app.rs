//! app --- The playground's state: one buffer, three editors, and a host's
//! decisions about style, help and the keys a terminal owns.
//!
//! This crate is a host, not an editor. `pearl-text`, `pearl-vim` and
//! `pearl-emacs` decide what a key means; this module feeds them that key
//! and keeps the state a screen needs to draw -- which style is live,
//! whether the help page is up, and what the last host command was. The
//! terminal itself is in `main`; everything here can be driven by a story
//! without one.

use pearl_emacs::Emacs;
use pearl_text::{Buffer, Command, Key, Outcome};
use pearl_vim::{Mode, Vim};

/// The words a person can try a motion or a search on, under the banner.
pub const SAMPLE: &str = "\
An editor is a set of keys and the shape of a hand.
Move with w and b, change with c and d, repeat with a dot.
In emacs, C-f and M-f walk, C-k takes the rest of a line.
Try /shape then n, or C-s shape in emacs.
";

/// A plain field: a small caret in a line of text. No modes, no verbs.
const PLAIN_BANNER: &str = r#" ____  _   __  ___  _   _
|  _ \| | / / |_ _|| | / /
| |_) | |/ /   | | | |/ /
|  __/|   <    | | |   <
|_|   |_|\_\  |___||_|\_\"#;

/// Vim: the letters fold into a V, the way operators take a motion.
const VIM_BANNER: &str = r#" __     __   __
 \ \   / /  / /
  \ \ / /  / /
   \ V /  / /
    \_/  /_/"#;

/// Emacs: a wider hand, with the chords a plain terminal cannot carry.
const EMACS_BANNER: &str = r#" _____ __  __  ___  ____  ___
| ____|  \/  |/ _ \|  _ \|_ _|
|  _| | |\/| | | | | |_) || |
| |___| |  | | |_| |  _ < | |
|_____|_|  |_|\___/|_| \_\___|"#;

/// Which editor answers the keys. F2 walks the three in this order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Style {
    Plain,
    Vim,
    Emacs,
}

impl Style {
    /// The short name used in the header and the status line.
    pub fn name(self) -> &'static str {
        match self {
            Style::Plain => "plain",
            Style::Vim => "vim",
            Style::Emacs => "emacs",
        }
    }

    /// A banner drawn into the draft when this style is chosen. Each style
    /// has its own: the logo is the first thing that says an editor changed.
    pub fn banner(self) -> &'static str {
        match self {
            Style::Plain => PLAIN_BANNER,
            Style::Vim => VIM_BANNER,
            Style::Emacs => EMACS_BANNER,
        }
    }

    /// The next style in the cycle. Every mode switch clears the draft, so
    /// a person always starts again on the banner's first blank line.
    pub fn next(self) -> Self {
        match self {
            Style::Plain => Style::Vim,
            Style::Vim => Style::Emacs,
            Style::Emacs => Style::Plain,
        }
    }
}

/// The whole playground. No terminal lives here.
pub struct App {
    buffer: Buffer,
    vim: Vim,
    emacs: Emacs,
    killed: String,
    style: Style,
    help: bool,
    notice: Option<String>,
}

/// Build the draft for a style: banner, a blank line for the caret, then
/// the words to practise on. The caret is put on that blank line, directly
/// under the logo, so the first key a person types goes somewhere visible.
fn fresh(style: Style) -> (Buffer, String) {
    let logo = style.banner();
    let text = format!("{logo}\n\n{SAMPLE}");
    let caret = logo.chars().count() + 1;
    let mut buffer = Buffer::new(text);
    buffer.set_caret(caret);
    (buffer, String::new())
}

impl App {
    /// A fresh playground: plain first, the simplest shape of all three.
    pub fn new() -> Self {
        let (buffer, killed) = fresh(Style::Plain);
        Self {
            buffer,
            vim: Vim::typing(),
            emacs: Emacs::new(),
            killed,
            style: Style::Plain,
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

    /// The plain field's kill string, kept across two keypresses.
    pub fn killed(&self) -> &str {
        &self.killed
    }

    /// Move to the next style. The screen is cleared by rebuilding the
    /// draft: a new banner, a caret under it, no words from the last style.
    pub fn toggle_style(&mut self) {
        self.style = self.style.next();
        let (buffer, killed) = fresh(self.style);
        self.buffer = buffer;
        self.killed = killed;
        self.vim = Vim::typing();
        self.emacs = Emacs::new();
        self.notice = Some(format!("{} keys", self.style.name()));
    }

    /// Show or hide the key list. Closing it keeps the draft as it was.
    pub fn toggle_help(&mut self) {
        self.help = !self.help;
    }

    /// Put the banner and sample back in the live style. Nothing here is
    /// saved anywhere, so a playground is safe to make a mess of.
    pub fn reset(&mut self) {
        let (buffer, killed) = fresh(self.style);
        self.buffer = buffer;
        self.killed = killed;
        self.vim = Vim::typing();
        self.emacs = Emacs::new();
        self.notice = Some(String::from("draft reset"));
    }

    /// The table the live style uses. Vim changes its table with its mode;
    /// plain and emacs have one each.
    pub fn map(&self) -> pearl_text::KeyMap {
        match self.style {
            Style::Plain => pearl_text::plain(),
            Style::Vim => match self.vim.mode() {
                Mode::Insert => pearl_vim::insert(),
                Mode::Normal | Mode::Visual | Mode::VisualLine => pearl_vim::normal(),
                _ => pearl_vim::normal(),
            },
            Style::Emacs => pearl_emacs::map(),
        }
    }

    /// Hand one key to the live style. A host command is only reported:
    /// there is no task to submit and no form to leave in a playground.
    pub fn press(&mut self, key: Key) -> Outcome {
        let map = self.map();
        let outcome = match self.style {
            Style::Plain => pearl_text::plain_handle(key, &mut self.buffer, &map, &mut self.killed),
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

    /// A one-line description of the live style. Vim names its mode and its
    /// pending key; emacs names a recording; both name a query being typed.
    pub fn status(&self) -> String {
        let editor = match self.style {
            Style::Plain => String::from("plain field"),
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
            Style::Plain => String::new(),
            Style::Vim => self
                .vim
                .pending()
                .map(|key| format!(" · pending {key}"))
                .unwrap_or_default(),
            Style::Emacs => self
                .emacs
                .recording()
                .map(|key| format!(" · recording {key}"))
                .unwrap_or_default(),
        };
        let query = match self.style {
            Style::Vim => self.vim.query(),
            Style::Emacs => self.emacs.query(),
            Style::Plain => None,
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
        format!("{} · {editor}{detail}{query}", self.style.name())
    }

    /// The keys the live style answers, in the order a hand meets them.
    pub fn keys(&self) -> Vec<(&'static str, &'static str)> {
        match self.style {
            Style::Plain => pearl_text::help(),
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
